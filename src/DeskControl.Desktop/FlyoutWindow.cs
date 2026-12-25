using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace DeskControl;
sealed class FlyoutWindow : Window
{
    readonly HostClient client;
    readonly StackPanel body = new() { Margin = new Thickness(14) };
    bool force;
    public FlyoutWindow(HostClient client)
    {
        this.client = client;
        Title = "Desk Control";
        Width = 320; MinWidth = 280; SizeToContent = SizeToContent.Height;
        WindowStyle = WindowStyle.None; ResizeMode = ResizeMode.NoResize; ShowInTaskbar = false; Topmost = true;
        Background = Ui.Brush("#10151D"); Foreground = Ui.Brush("#EDF3FA");
        Content = new Border { Background = Ui.Brush("#1B2330"), BorderBrush = Ui.Brush("#303D4E"), BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(12), Child = new ScrollViewer { Content = body, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, MaxHeight = 480 } };
        Deactivated += (_, _) => { if (!force) Hide(); };
        client.StateChanged += OnState;
        Closed += (_, _) => client.StateChanged -= OnState;
        PreviewKeyDown += (_, e) => { if (e.Key == Key.Escape) Hide(); };
    }
    void OnState(StateEnvelope _state) => Dispatcher.InvokeAsync(() => { if (IsVisible) _ = Render(); });
    public async void ShowNearTray()
    {
        var work = SystemParameters.WorkArea;
        Left = Math.Max(work.Left, work.Right - Width - 12);
        Top = Math.Max(work.Top, work.Bottom - 420);
        Show(); Activate();
        await Render();
        Top = Math.Max(work.Top, work.Bottom - ActualHeight - 12);
    }
    public void ForceClose() { force = true; Close(); }
    async Task Render()
    {
        body.Children.Clear();
        body.Children.Add(new TextBlock { Text = "快速控制", FontWeight = FontWeights.SemiBold, FontSize = 15, Margin = new Thickness(0, 0, 0, 8) });
        try
        {
            var state = client.State?.Devices ?? await client.Refresh();
            var output = state.Audio.Devices.FirstOrDefault(d => d.IsDefault);
            body.Children.Add(new TextBlock { Text = output?.Name ?? "没有默认输出", FontSize = 12, Foreground = Ui.Brush("#A5B5C8") });
            if (output != null && state.Audio.Error == null)
            {
                body.Children.Add(new BrightnessControl("主音量", state.Audio.Volume * 100, v => client.Set("audio.volume.set", "", v)));
                var mute = new Button { Content = state.Audio.Muted ? "取消静音" : "静音", HorizontalAlignment = HorizontalAlignment.Left };
                mute.Click += async (_, _) => { try { await client.Send("audio.mute.set", value: state.Audio.Muted ? 0 : 1); await Render(); } catch (Exception ex) { body.Children.Add(Ui.Note(ex.Message)); } };
                body.Children.Add(mute);
            }
            foreach (var display in state.Displays.Where(d => d.BrightnessSupported))
            {
                double percent = 100d * (display.Current - display.Minimum) / Math.Max(1, display.Maximum - display.Minimum);
                body.Children.Add(new BrightnessControl(display.Name, percent, v => client.Set("display.brightness.set", display.Id, v)));
            }
            if (!state.Displays.Any(d => d.BrightnessSupported)) body.Children.Add(Ui.Note("没有可调节硬件亮度的屏幕。"));
        }
        catch (Exception ex) { body.Children.Add(Ui.Note(ex.Message)); }
    }
}
