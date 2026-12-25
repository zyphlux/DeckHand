using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace DeckHand;
public partial class MainWindow : Window
{
    readonly StackPanel content = new();
    readonly TextBlock status = new() { FontSize = 11, Foreground = Ui.Brush(Theme.Muted), Text = "正在连接后台主机", Visibility = Visibility.Collapsed, Margin = new Thickness(16, 0, 16, 8) };
    readonly Grid statusDot = Theme.Dot(Theme.Warn, 7);
    readonly TextBlock statusLabel = new() { Text = "连接中", FontFamily = Theme.Mono, FontSize = 11, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(4, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center, TextWrapping = TextWrapping.NoWrap, TextTrimming = TextTrimming.CharacterEllipsis };
    readonly HostClient client;
    readonly ConfigurationStore configuration;
    readonly string windowKey;
    readonly string? initialDeckPageId;
    readonly System.Windows.Threading.DispatcherTimer syncTimer = new() { Interval = TimeSpan.FromMilliseconds(400) };
    StateEnvelope? pendingState;
    bool closed, reading, ready, preview, kiosk, hideOnClose = true;
    int zone;
    readonly CheckBox touch = new() { Content = "触摸切页" };
    int renderVersion;
    Point? touchStart;
    Point? deckMouseStart;
    readonly System.Windows.Threading.DispatcherTimer saveTimer = new() { Interval = TimeSpan.FromMilliseconds(500) };
    readonly HashSet<string> busyWidgets = [];
    Border? chrome;
    WrapPanel? pageStrip;
    public string WindowKey => windowKey;
    public MainWindow(HostClient client, bool preview = false, string windowKey = "main", string? deckPageId = null)
    {
        this.client = client; this.preview = preview;
        this.windowKey = windowKey; initialDeckPageId = deckPageId;
        configuration = new(HostRuntime.DataDirectory, windowKey);
        InitializeDeck();
        Title = "DeckHand"; Width = 720; Height = 650; MinWidth = 380; MinHeight = 360;
        Content = BuildShell();
        Theme.ApplyChrome(this);
        saveTimer.Tick += (_, _) => { saveTimer.Stop(); Save(); };
        syncTimer.Tick += async (_, _) =>
        {
            if (closed) { syncTimer.Stop(); return; }
            if (reading || deckEditing || Mouse.Captured != null || IsKeyboardFocusWithin && Keyboard.FocusedElement is TextBox || HasDeckPendingWork() || busyWidgets.Count > 0) return;
            syncTimer.Stop();
            if (pendingState is not StateEnvelope next) return;
            pendingState = null;
            await Render(next);
        };
        client.StateChanged += OnStateChanged;
        LocationChanged += (_, _) => ScheduleSave(); SizeChanged += (_, _) => ScheduleSave();
        touch.Checked += (_, _) => ScheduleSave(); touch.Unchecked += (_, _) => ScheduleSave();
        PreviewKeyDown += (_, e) =>
        {
            if (e.Key == Key.Escape && kiosk) { SetKiosk(false); e.Handled = true; return; }
            if (Keyboard.Modifiers == ModifierKeys.Control && e.Key is Key.PageDown or Key.PageUp) { FlipDeck(e.Key == Key.PageDown ? 1 : -1); e.Handled = true; }
        };
        var root = (FrameworkElement)Content;
        root.TouchDown += (_, e) => { if (touch.IsChecked == true && !deckEditing && e.OriginalSource is Panel) touchStart = e.GetTouchPoint(root).Position; };
        root.TouchUp += (_, e) => { if (touchStart is Point start) { var end = e.GetTouchPoint(root).Position; if (Math.Abs(end.X - start.X) > 80 && Math.Abs(end.Y - start.Y) < 50) FlipDeck(end.X < start.X ? 1 : -1); } touchStart = null; };
        root.PreviewMouseLeftButtonDown += (_, e) =>
        {
            if (!deckEditing && e.StylusDevice == null && ReferenceEquals(e.OriginalSource, deckCanvas))
            { deckMouseStart = e.GetPosition(root); Mouse.Capture(root); }
        };
        root.PreviewMouseLeftButtonUp += (_, e) =>
        {
            if (deckMouseStart is not Point start) return;
            var end = e.GetPosition(root); deckMouseStart = null; Mouse.Capture(null);
            if (Math.Abs(end.X - start.X) > 80 && Math.Abs(end.Y - start.Y) < 50) FlipDeck(end.X < start.X ? 1 : -1);
        };
        SourceInitialized += (_, _) =>
        {
            var handle = new System.Windows.Interop.WindowInteropHelper(this).Handle;
            WindowPlacement.EnsureVisible(handle);
            if (zone > 0) WindowPlacement.Place(handle, zone);
        };
        Loaded += async (_, _) => { if (!preview) { Restore(); ready = true; await Render(); } };
        Closing += OnClosing;
    }
    void OnClosing(object? sender, System.ComponentModel.CancelEventArgs e)
    {
        if (!preview && ready) Save();
        if (!preview && hideOnClose && !App.IsExiting)
        {
            e.Cancel = true;
            Hide();
            return;
        }
        closed = true;
        client.StateChanged -= OnStateChanged;
        saveTimer.Stop();
        syncTimer.Stop();
        deckTimer.Stop();
    }
    public void Reveal()
    {
        Show();
        if (WindowState == WindowState.Minimized) WindowState = WindowState.Normal;
        Activate();
    }
    void OpenDeckWindow()
    {
        if (preview) return;
        var key = "d" + deckPageId.Replace("-", "");
        if (key.Length > 40) key = key[..40];
        var existing = Application.Current.Windows.OfType<MainWindow>().FirstOrDefault(w => w.windowKey == key);
        if (existing != null) { existing.Reveal(); return; }
        new MainWindow(client, windowKey: key, deckPageId: deckPageId).Show();
    }
    void OnStateChanged(StateEnvelope state)
    {
        if (reading || closed) return;
        Dispatcher.InvokeAsync(() =>
        {
            if (closed || !ready || reading) return;
            pendingState = client.State ?? state;
            syncTimer.Stop();
            syncTimer.Start();
        });
    }
    void ScheduleSave() { if (preview || !ready) return; saveTimer.Stop(); saveTimer.Start(); }
    void Restore()
    {
        var s = configuration.Load(new WindowSettings());
        Width = s.Width; Height = s.Height;
        Left = Math.Clamp(s.Left, SystemParameters.VirtualScreenLeft, SystemParameters.VirtualScreenLeft + Math.Max(0, SystemParameters.VirtualScreenWidth - Width));
        Top = Math.Clamp(s.Top, SystemParameters.VirtualScreenTop, SystemParameters.VirtualScreenTop + Math.Max(0, SystemParameters.VirtualScreenHeight - Height));
        touch.IsChecked = s.TouchPaging;
        kiosk = s.Kiosk; zone = s.Zone;
        ApplyKioskChrome();
        if (configuration.LoadError != null) ShowStatus("配置无法读取，使用默认布局", true);
    }
    void Save()
    {
        try
        {
            var r = WindowState == WindowState.Normal ? new Rect(Left, Top, Width, Height) : RestoreBounds;
            configuration.Save(new(1, r.Left, r.Top, r.Width, r.Height, 0, touch.IsChecked == true, kiosk, zone));
        }
        catch (Exception ex) { HostRuntime.Log("Window settings save failed: " + ex.GetType().Name); }
    }
    void PlaceZone(int next)
    {
        WindowState = WindowState.Normal;
        zone = next;
        var handle = new System.Windows.Interop.WindowInteropHelper(this).Handle;
        if (handle != IntPtr.Zero) WindowPlacement.Place(handle, next);
        ScheduleSave();
    }
    void SetKiosk(bool on)
    {
        kiosk = on;
        if (on && zone == 0) zone = 5;
        ApplyKioskChrome();
        if (on) PlaceZone(zone == 0 ? 5 : zone);
        ScheduleSave();
    }
    void ApplyKioskChrome()
    {
        WindowStyle = kiosk ? WindowStyle.None : WindowStyle.SingleBorderWindow;
        ResizeMode = kiosk ? ResizeMode.NoResize : ResizeMode.CanResize;
        if (chrome != null) chrome.Padding = new Thickness(16, kiosk ? 6 : 12, 16, 10);
    }
    void ShowStatus(string text, bool error = false)
    {
        status.Text = text;
        status.Foreground = Ui.Brush(error ? Theme.Danger : Theme.Muted);
        status.Visibility = error || deckEditing ? Visibility.Visible : Visibility.Collapsed;
        Theme.SetDot(statusDot, error ? Theme.Danger : Theme.Accent);
        statusLabel.Text = error ? "异常" : text;
        statusLabel.Foreground = Ui.Brush(error ? Theme.Danger : Theme.Muted);
        if (statusPill != null) statusPill.ToolTip = text;
    }
    async Task RunWidget(string id, Func<Task> action)
    {
        if (!busyWidgets.Add(id)) return;
        ShowStatus("正在应用…");
        try { await action(); if (deckState != null) ShowDeck(client.State?.Devices ?? deckState); ShowStatus("在线 · " + (client.State?.ObservedAt.ToLocalTime().ToString("HH:mm:ss") ?? "")); }
        catch (Exception ex) { ShowStatus(ex.Message, true); }
        finally { busyWidgets.Remove(id); }
    }
    async Task Render(StateEnvelope? supplied = null)
    {
        deckTimer.Stop();
        int version = ++renderVersion;
        try
        {
            DeviceState state;
            if (supplied != null) state = supplied.Devices;
            else { reading = true; try { state = await client.Refresh(); } finally { reading = false; } }
            if (version != renderVersion || closed) return;
            ShowStatus($"在线 · {client.State?.ObservedAt.ToLocalTime():HH:mm:ss}");
            ShowDeck(state);
        }
        catch (Exception ex)
        {
            if (version != renderVersion) return;
            ShowStatus("离线或请求超时；不会自动重放操作。 " + ex.Message, true);
        }
    }
    public Task InitializePreview() { ready = true; return Render(); }
    public void ForceClose() { hideOnClose = false; Close(); }
}
