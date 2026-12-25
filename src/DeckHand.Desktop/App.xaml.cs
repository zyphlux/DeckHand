using System.Windows;
using System.IO;
using System.Text.Json;

namespace DeckHand;
public partial class App : Application
{
    public static bool IsExiting { get; private set; }
    TrayService? tray;
    protected override async void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        if (e.Args.Length == 1 && e.Args[0] == "--display-worker")
        { await DisplayWorker.Run(); Shutdown(); return; }
        if (e.Args.Length == 2 && e.Args[0] == "--worker-check")
        {
            var state = await new DisplayWorker().Read();
            File.WriteAllText(e.Args[1], JsonSerializer.Serialize(state)); Shutdown(); return;
        }
        if (e.Args.Length == 1 && e.Args[0] == "--host")
        {
            ShutdownMode = ShutdownMode.OnExplicitShutdown;
            try { await HostRuntime.Run(); } catch (Exception ex) { HostRuntime.Log("Host failure: " + ex.GetType().Name); }
            Shutdown(); return;
        }
        var client = new HostClient();
        if (e.Args.Length == 2 && e.Args[0] == "--deck-check")
        {
            ShutdownMode = ShutdownMode.OnExplicitShutdown;
            using var simulated = new SimulatedAdapter(); var service = new CommandService(simulated); var shared = new HostClient(service.Handle);
            var window = new MainWindow(shared, true); await window.InitializePreview(); int checks = window.ExerciseDeckPreview(e.Args[1]); window.ForceClose();
            File.WriteAllText(Path.Combine(e.Args[1], "checks.json"), JsonSerializer.Serialize(new { checks, writes = simulated.Writes })); Shutdown(simulated.Writes == 0 ? 0 : 1); return;
        }
        if (e.Args.Length == 2 && e.Args[0] == "--multiwindow-check")
        {
            ShutdownMode = ShutdownMode.OnExplicitShutdown;
            using var simulated = new SimulatedAdapter();
            var service = new CommandService(simulated);
            var shared = new HostClient(service.Handle);
            var first = new StudioWindow(shared, true, "studio-a", 1);
            var second = new StudioWindow(shared, true, "studio-b", 1);
            await first.InitializePreview(); await second.InitializePreview();
            await shared.Set("display.brightness.set", "demo-display", 73);
            await Task.Delay(900);
            static bool Shows(Window window, int value) => Ui.LogicalTree(window).OfType<BrightnessControl>().Any(c => c.Readout == value.ToString() && Math.Abs(c.Value - value) < 0.01);
            bool synced = Shows(first, 73) && Shows(second, 73);
            first.Close();
            await shared.Set("display.brightness.set", "demo-display", 64); await Task.Delay(900);
            bool survivor = Shows(second, 64); second.Close();
            File.WriteAllText(e.Args[1], JsonSerializer.Serialize(new { synced, survivor, writes = simulated.Writes }));
            Shutdown(synced && survivor && simulated.Writes == 2 ? 0 : 1); return;
        }
        if (e.Args.Length == 2 && e.Args[0] == "--ipc-check")
        {
            Environment.SetEnvironmentVariable("DECKHAND_TEST_INSTANCE", ".test." + Guid.NewGuid().ToString("N"));
            try
            {
                await client.EnsureStarted();
                await client.Refresh();
                File.WriteAllText(e.Args[1], JsonSerializer.Serialize(client.State, new JsonSerializerOptions { WriteIndented = true }));
                await client.Send("metrics.get"); await Task.Delay(1100);
                var metrics = await client.Send("metrics.get");
                File.WriteAllText(e.Args[1] + ".metrics.json", JsonSerializer.Serialize(metrics.Metrics));
            }
            finally { try { await client.Send("host.stop"); } catch { } }
            Shutdown(); return;
        }
        if (e.Args.Length == 2 && e.Args[0] == "--layout-test")
        {
            ShutdownMode = ShutdownMode.OnExplicitShutdown;
            using var simulated = new SimulatedAdapter();
            var service = new CommandService(simulated);
            client = new HostClient(async command =>
            {
                var reply = await service.Handle(command);
                return reply.State is StateEnvelope snapshot ? reply with { State = snapshot with { Devices = snapshot.Devices with { Bluetooth = [new("demo-phone", "演示手机 · iPhone")], ConnectedBluetoothId = "demo-phone", BluetoothStatus = "蓝牙音频已建立" } } } : reply;
            });
            Directory.CreateDirectory(e.Args[1]);
            foreach (var size in new[] { new Size(360, 320), new Size(480, 640), new Size(960, 540), new Size(1200, 800) })
            {
                var window = new MainWindow(client, true); await window.InitializePreview();
                RenderWindow(window, size, Path.Combine(e.Args[1], $"layout-{size.Width}x{size.Height}.png"));
                window.BeginEditPreview();
                RenderWindow(window, size, Path.Combine(e.Args[1], $"layout-edit-{size.Width}x{size.Height}.png"));
                window.ForceClose();
            }
            foreach (var size in new[] { new Size(360, 320), new Size(960, 540) })
            for (int section = 0; section < 6; section++)
            {
                var studio = new StudioWindow(client, true, "studio-layout", section); await studio.InitializePreview();
                RenderWindow(studio, size, Path.Combine(e.Args[1], $"studio-{section}-{size.Width}x{size.Height}.png"));
                studio.Close();
            }
            var flyout = new FlyoutWindow(client); await flyout.RenderPreview();
            RenderWindow(flyout, new Size(356, 460), Path.Combine(e.Args[1], "flyout-356x460.png"));
            flyout.ForceClose();
            Shutdown(); return;
        }
        if (e.Args.Length == 2 && e.Args[0] == "--diagnose")
        {
            List<BluetoothItem> bluetooth = []; string? bluetoothError = null;
            try { bluetooth = await BluetoothAudio.Read(); } catch (Exception ex) { bluetoothError = ex.Message; }
            var report = new { timestamp = DateTimeOffset.Now, os = Environment.OSVersion.ToString(),
                audio = AudioDevices.Read(), displays = Displays.Read(),
                bluetooth, bluetoothError,
                note = "Read-only M0 probe. No settings changed. Bluetooth playback and LAN not validated." };
            File.WriteAllText(e.Args[1], JsonSerializer.Serialize(report, new JsonSerializerOptions { WriteIndented = true }));
            Shutdown();
            return;
        }
        try
        {
            ShutdownMode = ShutdownMode.OnExplicitShutdown;
            await client.EnsureStarted();
            tray = new TrayService(client);
            new MainWindow(client).Show();
        }
        catch (Exception ex) { MessageBox.Show(ex.Message, "DeckHand 启动失败"); Shutdown(); }
    }
    protected override void OnExit(ExitEventArgs e)
    {
        tray?.Dispose();
        base.OnExit(e);
    }
    static void RenderWindow(Window window, Size size, string path)
    {
        var root = (FrameworkElement)window.Content;
        root.Measure(size); root.Arrange(new Rect(size)); root.UpdateLayout();
        if (window is MainWindow main) main.VerifyPreviewLayout();
        if (window is StudioWindow studio) studio.VerifyPreviewLayout();
        var bitmap = new System.Windows.Media.Imaging.RenderTargetBitmap((int)size.Width, (int)size.Height, 96, 96, System.Windows.Media.PixelFormats.Pbgra32);
        bitmap.Render(root);
        var encoder = new System.Windows.Media.Imaging.PngBitmapEncoder(); encoder.Frames.Add(System.Windows.Media.Imaging.BitmapFrame.Create(bitmap));
        using var stream = File.Create(path); encoder.Save(stream);
    }
    public static void ShowControl(HostClient client)
    {
        var existing = Current.Windows.OfType<MainWindow>().FirstOrDefault(w => w.WindowKey == "main") ?? Current.Windows.OfType<MainWindow>().FirstOrDefault();
        if (existing != null) { existing.Reveal(); return; }
        new MainWindow(client).Show();
    }
    public static void ShowStudio(HostClient client, int section = 0)
    {
        var existing = Current.Windows.OfType<StudioWindow>().FirstOrDefault(w => w.WindowKey == "studio");
        if (existing != null) { existing.Show(); if (existing.WindowState == WindowState.Minimized) existing.WindowState = WindowState.Normal; existing.Activate(); return; }
        new StudioWindow(client, windowKey: "studio", section: section).Show();
    }
    public static async void ExitApp(HostClient client)
    {
        IsExiting = true;
        try { await client.Send("host.stop"); } catch { }
        foreach (var window in Current.Windows.OfType<MainWindow>().ToList()) window.ForceClose();
        Current.Shutdown();
    }
}
