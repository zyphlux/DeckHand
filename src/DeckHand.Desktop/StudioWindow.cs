using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Shapes;

namespace DeckHand;
public sealed class StudioWindow : Window
{
    readonly HostClient client;
    readonly ConfigurationStore configuration;
    readonly string windowKey;
    readonly WrapPanel cards = new();
    readonly StackPanel sidebar = new();
    readonly Border sidebarFrame = new();
    readonly WrapPanel compactNav = new() { Margin = new Thickness(0, 0, 0, 14) };
    readonly List<Button> navButtons = [];
    readonly List<Button> compactButtons = [];
    readonly StackPanel tools = new() { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Top, HorizontalAlignment = HorizontalAlignment.Left };
    readonly TextBlock pageOverline = Theme.Overline("");
    readonly TextBlock pageTitle = new() { FontSize = 26, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 2) };
    readonly TextBlock pageSubtitle = new() { FontSize = 12.5, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(0, 0, 0, 18) };
    readonly TextBlock status = new() { FontSize = 11, FontFamily = Theme.Mono, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(6, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap };
    readonly Grid statusDot = Theme.Dot(Theme.Warn, 6);
    readonly string[] titles = ["音频", "显示器", "快捷操作", "手机与设备", "性能", "场景"];
    readonly string[] overlines = ["AUDIO", "DISPLAYS", "ACTIONS", "DEVICES", "PERFORMANCE", "SCENES"];
    readonly string[] icons = ["\uE767", "\uE7F4", "\uE8A5", "\uE8EA", "\uE9D9", "\uE945"];
    readonly string[] descriptions = ["选择声音去向，随时调整音量。", "独立调整每一块屏幕。", "把常用操作放在触手可及的位置。", "接收手机声音，管理连接。", "查看电脑当前的运行状态。", "一键切换你保存的设备设置。"];
    readonly System.Windows.Threading.DispatcherTimer syncTimer = new() { Interval = TimeSpan.FromMilliseconds(400) };
    readonly System.Windows.Threading.DispatcherTimer saveTimer = new() { Interval = TimeSpan.FromMilliseconds(500) };
    readonly System.Windows.Threading.DispatcherTimer metricsTimer = new() { Interval = TimeSpan.FromSeconds(2) };
    readonly bool preview;
    StateEnvelope? pendingState;
    ScrollViewer? pageScroll;
    MetricsView? metricsView;
    bool closed, reading, ready, busy, sampling;
    int section, renderVersion;
    readonly ColumnDefinition sidebarColumn = new();
    /// <summary>Readouts on the performance page.</summary>
    sealed record MetricTile(TextBlock Value, TextBlock Unit, ColumnDefinition? Fill, ColumnDefinition? Rest);
    sealed record MetricsView(MetricTile Cpu, MetricTile Memory, MetricTile Down, MetricTile Up, TextBlock Footer);
    public string WindowKey => windowKey;
    public StudioWindow(HostClient client, bool preview = false, string windowKey = "studio", int section = 0)
    {
        this.client = client; this.preview = preview; this.windowKey = windowKey; this.section = Math.Clamp(section, 0, 5);
        configuration = new(HostRuntime.DataDirectory, windowKey);
        Title = "DeckHand · 工作室"; Width = 960; Height = 700; MinWidth = 380; MinHeight = 360;
        Content = Build();
        Theme.ApplyChrome(this);
        saveTimer.Tick += (_, _) => { saveTimer.Stop(); Save(); };
        metricsTimer.Tick += async (_, _) => await SampleMetrics();
        syncTimer.Tick += async (_, _) =>
        {
            if (closed) { syncTimer.Stop(); return; }
            if (busy || reading || Mouse.Captured != null || IsKeyboardFocusWithin && Keyboard.FocusedElement is TextBox ||
                cards.Children.OfType<Border>().SelectMany(b => Ui.LogicalTree(b).OfType<BrightnessControl>()).Any(c => c.HasPendingWork)) return;
            syncTimer.Stop();
            if (pendingState is not StateEnvelope next) return;
            pendingState = null;
            if (section is 2 or 5) { Status("主机状态已更新；刷新可载入（会清空未保存表单）"); return; }
            await Render(next);
        };
        client.StateChanged += OnStateChanged;
        LocationChanged += (_, _) => ScheduleSave(); SizeChanged += (_, _) => ScheduleSave();
        Loaded += async (_, _) => { if (!preview) { Restore(); ready = true; await Render(); } };
        Closing += (_, _) => { closed = true; client.StateChanged -= OnStateChanged; saveTimer.Stop(); metricsTimer.Stop(); syncTimer.Stop(); if (!preview && ready) Save(); };
        SourceInitialized += (_, _) => WindowPlacement.EnsureVisible(new System.Windows.Interop.WindowInteropHelper(this).Handle);
    }
    Grid Build()
    {
        Background = Ui.Brush(Theme.Canvas); Foreground = Ui.Brush(Theme.Text); FontFamily = Theme.UiFont; FontSize = 13;
        var root = new Grid();
        root.Children.Add(Theme.Backdrop());
        var layout = new Grid();
        root.Children.Add(layout);
        layout.ColumnDefinitions.Add(sidebarColumn); layout.ColumnDefinitions.Add(new ColumnDefinition());

        var brand = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(22, 24, 16, 26) };
        brand.Children.Add(Theme.Logo(30));
        var words = new StackPanel { Margin = new Thickness(11, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center };
        words.Children.Add(new TextBlock { Text = "DeckHand", FontFamily = Theme.Numeric, FontSize = 17, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0), TextWrapping = TextWrapping.NoWrap });
        words.Children.Add(new TextBlock { Text = "工作室 · 设备与场景库", FontSize = 11, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(0, 1, 0, 0), TextWrapping = TextWrapping.NoWrap });
        brand.Children.Add(words);
        sidebar.Children.Add(brand);
        var library = Theme.Overline("LIBRARY", Theme.Faint); library.Margin = new Thickness(26, 0, 12, 8);
        sidebar.Children.Add(library);
        for (int i = 0; i < 6; i++)
        {
            int index = i;
            var button = new Button { Style = Ui.Style("NavButton"), Content = new StackPanel { Orientation = Orientation.Horizontal, Children = { Ui.Glyph(icons[i], 15, null, true), new TextBlock { Text = titles[i], Margin = new Thickness(12, 0, 0, 0) } } } };
            button.Click += async (_, _) => await Navigate(index);
            navButtons.Add(button); sidebar.Children.Add(button);
            var compact = Ui.IconButton(icons[i], titles[i], async () => await Navigate(index), 15);
            compact.MinWidth = 40; compact.MinHeight = 36; compact.Margin = new Thickness(0, 0, 6, 0);
            compactButtons.Add(compact); compactNav.Children.Add(compact);
        }
        sidebarFrame.Background = Theme.Tint(Theme.Chrome, 0xD0);
        sidebarFrame.BorderBrush = Ui.Brush(Theme.Line); sidebarFrame.BorderThickness = new Thickness(0, 0, 1, 0);
        sidebarFrame.Child = new ScrollViewer { Content = sidebar, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        layout.Children.Add(sidebarFrame);

        var body = new DockPanel { Margin = new Thickness(28, 22, 20, 12) }; Grid.SetColumn(body, 1); layout.Children.Add(body);
        DockPanel.SetDock(compactNav, Dock.Top); body.Children.Add(compactNav);
        var header = new DockPanel { Margin = new Thickness(0, 0, 8, 0) };
        DockPanel.SetDock(tools, Dock.Right); header.Children.Add(tools);
        tools.Children.Add(Ui.GlyphButton("\uE72C", "刷新", async () => await Render(), "GhostButton"));
        var open = Ui.GlyphButton("\uE8A7", "控制面", () => App.ShowControl(client), "PrimaryButton"); open.Margin = new Thickness(0, 4, 0, 4);
        tools.Children.Add(open);
        header.Children.Add(new StackPanel { Children = { pageOverline, pageTitle, pageSubtitle } });
        DockPanel.SetDock(header, Dock.Top); body.Children.Add(header);
        var footer = new DockPanel { Margin = new Thickness(0, 8, 0, 0) };
        DockPanel.SetDock(statusDot, Dock.Left); footer.Children.Add(statusDot); footer.Children.Add(status);
        DockPanel.SetDock(footer, Dock.Bottom); body.Children.Add(footer);
        pageScroll = new ScrollViewer { Content = cards, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        pageScroll.SizeChanged += (_, _) => ResizeCards();
        pageScroll.ScrollChanged += (_, e) => { if (e.ViewportWidthChange != 0) ResizeCards(); };
        body.Children.Add(pageScroll);
        root.SizeChanged += (_, _) => ResizeShell(root.ActualWidth);
        Highlight(); return root;
    }
    async Task Navigate(int index) { section = index; Highlight(); if (ready) { ScheduleSave(); await Render(); } }
    void Highlight()
    {
        pageOverline.Text = $"0{section + 1}  ·  {overlines[section]}";
        pageTitle.Text = titles[section]; pageSubtitle.Text = descriptions[section] + (preview ? "  ·  演示数据" : "");
        Title = "DeckHand · " + titles[section];
        for (int i = 0; i < navButtons.Count; i++)
        {
            navButtons[i].Style = Ui.Style(i == section ? "NavButtonActive" : "NavButton");
            compactButtons[i].Foreground = Ui.Brush(i == section ? Theme.Accent : Theme.Muted);
            compactButtons[i].Background = i == section ? Theme.Tint(Theme.Accent, 0x1C) : Brushes.Transparent;
            compactButtons[i].BorderBrush = i == section ? Theme.Tint(Theme.Accent, 0x50) : Brushes.Transparent;
        }
        ResizeShell(ActualWidth);
    }
    void ResizeShell(double width)
    {
        bool wide = width >= 780;
        // Narrow windows: header buttons move under the title so it keeps its full width.
        DockPanel.SetDock(tools, wide ? Dock.Right : Dock.Bottom);
        tools.Margin = wide ? new Thickness(12, 4, 0, 0) : new Thickness(0, -8, 0, 12);
        sidebarColumn.Width = new GridLength(wide ? 232 : 0);
        sidebarFrame.Visibility = wide ? Visibility.Visible : Visibility.Collapsed;
        compactNav.Visibility = wide ? Visibility.Collapsed : Visibility.Visible;
        ResizeCards();
    }
    void ResizeCards()
    {
        double available = Math.Max(260, pageScroll?.ViewportWidth > 0 ? pageScroll.ViewportWidth : pageScroll?.ActualWidth > 0 ? pageScroll.ActualWidth : ActualWidth - 48);
        double width = available >= 740 ? (available / 2) - 14 : available - 14;
        foreach (FrameworkElement c in cards.Children) c.Width = width;
    }
    StackPanel Card(string title, string? glyph = null, string accent = Theme.Accent) { var panel = Ui.Card(cards, title, glyph, accent); ResizeCards(); return panel; }
    void Status(string text, bool error = false)
    {
        status.Text = text;
        status.Foreground = Ui.Brush(error ? Theme.Danger : Theme.Muted);
        Theme.SetDot(statusDot, error ? Theme.Danger : busy ? Theme.Warn : Theme.Accent);
    }
    void OnStateChanged(StateEnvelope state)
    {
        if (reading || closed) return;
        Dispatcher.InvokeAsync(() =>
        {
            if (closed || !ready || reading) return;
            pendingState = client.State ?? state; syncTimer.Stop(); syncTimer.Start();
        });
    }
    void ScheduleSave() { if (preview || !ready) return; saveTimer.Stop(); saveTimer.Start(); }
    void Restore()
    {
        var s = configuration.Load(new WindowSettings(Page: section));
        Width = s.Width; Height = s.Height;
        Left = Math.Clamp(s.Left, SystemParameters.VirtualScreenLeft, SystemParameters.VirtualScreenLeft + Math.Max(0, SystemParameters.VirtualScreenWidth - Width));
        Top = Math.Clamp(s.Top, SystemParameters.VirtualScreenTop, SystemParameters.VirtualScreenTop + Math.Max(0, SystemParameters.VirtualScreenHeight - Height));
        section = Math.Clamp(s.Page, 0, 5); Highlight();
        if (configuration.LoadError != null) Status("配置无法读取，使用默认布局", true);
    }
    void Save()
    {
        try { var r = WindowState == WindowState.Normal ? new Rect(Left, Top, Width, Height) : RestoreBounds; configuration.Save(new(1, r.Left, r.Top, r.Width, r.Height, section)); }
        catch (Exception ex) { HostRuntime.Log("Window settings save failed: " + ex.GetType().Name); }
    }
    async Task Run(Func<Task> action)
    {
        if (busy) return; busy = true; cards.IsEnabled = false; Status("正在应用，请稍候…");
        string? failure = null;
        try { await action(); Status("已完成"); }
        catch (Exception ex) { failure = ex.Message; }
        finally { busy = false; cards.IsEnabled = true; }
        if (failure == null) await Render();
        if (failure != null) Status(failure, true);
    }
    public async Task InitializePreview() { ready = true; await Render(); }
    public void VerifyPreviewLayout()
    {
        if (!preview) throw new InvalidOperationException("仅供模拟布局检查");
        Ui.VerifySliders(cards, pageScroll!.ViewportWidth);
    }
    async Task Render(StateEnvelope? supplied = null)
    {
        metricsTimer.Stop(); metricsView = null;
        int version = ++renderVersion;
        Status("正在读取主机状态…");
        try
        {
            DeviceState state;
            if (supplied != null) state = supplied.Devices;
            else { reading = true; try { state = await client.Refresh(); } finally { reading = false; } }
            if (version != renderVersion || closed) return;
            cards.Children.Clear();
            Status($"在线 · 更新于 {client.State?.ObservedAt.ToLocalTime():HH:mm:ss}");
            if (section == 0) ShowAudio(state);
            if (section == 1) ShowDisplays(state);
            if (section == 2) ShowActions(state);
            if (section == 3) ShowPhones(state);
            if (section == 4)
            {
                ShowPerformance();
                if (!preview) { await SampleMetrics(); metricsTimer.Start(); }
            }
            if (section == 5) ShowScenes(state);
        }
        catch (Exception ex)
        {
            if (version != renderVersion) return;
            cards.Children.Clear(); Card("主机状态不可用", "\uE783", Theme.Danger).Children.Add(Ui.Notice(ex.Message, Theme.Danger)); Status("离线或请求超时；不会自动重放操作，请重连后刷新", true);
        }
    }

    // ---- Building blocks ----
    /// <summary>Selectable device row: radio dot, name, "current" chip, optional pin button.</summary>
    void DeviceRow(Panel panel, string name, bool current, Func<Task>? select, Button? pin = null)
    {
        var row = new DockPanel();
        if (pin != null) { pin.Margin = new Thickness(6, 0, 0, 0); DockPanel.SetDock(pin, Dock.Right); row.Children.Add(pin); }
        var content = new DockPanel();
        var radio = new Grid { Width = 16, Height = 16, Margin = new Thickness(0, 0, 12, 0), VerticalAlignment = VerticalAlignment.Center };
        radio.Children.Add(new Ellipse { Stroke = Ui.Brush(current ? Theme.Accent : Theme.LineStrong), StrokeThickness = 1.5 });
        if (current) radio.Children.Add(new Ellipse { Width = 8, Height = 8, Fill = Ui.Brush(Theme.Accent) });
        DockPanel.SetDock(radio, Dock.Left); content.Children.Add(radio);
        if (current) { var chip = Theme.Chip("当前", Theme.Accent, false); chip.Margin = new Thickness(8, 0, 0, 0); DockPanel.SetDock(chip, Dock.Right); content.Children.Add(chip); }
        content.Children.Add(new TextBlock { Text = name, TextTrimming = TextTrimming.CharacterEllipsis, Margin = new Thickness(0) });
        var button = new Button { Content = content, Style = Ui.Style(current ? "RowButtonActive" : "RowButton"), Cursor = current ? Cursors.Arrow : Cursors.Hand };
        if (select != null) button.Click += async (_, _) => { if (!current) await Run(select); };
        row.Children.Add(button);
        panel.Children.Add(row);
    }
    /// <summary>List item with a title, chips and trailing actions.</summary>
    StackPanel ItemRow(Panel panel, string title, IEnumerable<FrameworkElement> chips, out WrapPanel actions)
    {
        var box = new Border { Background = Ui.Brush(Theme.Input), BorderBrush = Ui.Brush(Theme.Line), BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(12), Padding = new Thickness(14, 10, 8, 8), Margin = new Thickness(0, 3, 0, 3) };
        var stack = new StackPanel();
        stack.Children.Add(new TextBlock { Text = title, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 4), TextTrimming = TextTrimming.CharacterEllipsis });
        var chipRow = new WrapPanel(); foreach (var chip in chips) { chip.Margin = new Thickness(0, 0, 6, 2); chipRow.Children.Add(chip); }
        if (chipRow.Children.Count > 0) stack.Children.Add(chipRow);
        actions = new WrapPanel { Margin = new Thickness(0, 4, 0, 0) };
        stack.Children.Add(actions);
        box.Child = stack; panel.Children.Add(box);
        return stack;
    }
    static IEnumerable<FrameworkElement> KeyCaps(string? shortcut) => string.IsNullOrWhiteSpace(shortcut) ? [] :
        shortcut.Split('+', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries).Select(k => (FrameworkElement)Theme.Chip(k, Theme.Accent2));
    Button Pin(string label, string kind, string? target, string title)
    {
        var b = Ui.IconButton("\uE718", "放到控制面 · " + label, () => PlaceOnDeck(kind, target, title), 13);
        b.Foreground = Ui.Brush(Theme.Muted); return b;
    }
    /// <param name="caption">Button text when one card offers several pins, e.g. "硬件亮度 → 控制面".</param>
    void PlaceButton(Panel panel, string label, string kind, string? target, string title, string caption = "放到控制面")
    {
        var b = Ui.GlyphButton("\uE718", caption, () => PlaceOnDeck(kind, target, title), "GhostButton"); b.ToolTip = "放到控制面 · " + label; panel.Children.Add(b);
    }
    static WrapPanel Actions(Panel panel) { var row = new WrapPanel { Margin = new Thickness(0, 10, 0, 0) }; panel.Children.Add(row); return row; }

    // ---- Sections ----
    void ShowAudio(DeviceState state)
    {
        var panel = Card("音频输出", "\uE767");
        if (state.Audio.Error != null) panel.Children.Add(Ui.Notice(state.Audio.Error, Theme.Danger));
        foreach (var device in state.Audio.Devices)
            DeviceRow(panel, device.Name, device.IsDefault, async () => await client.Send("audio.output.set", device.Id), device.IsDefault ? null : Pin("切换音频输出", "audio-device", device.Id, device.Name));
        if (state.Audio.Devices.Any(d => d.IsDefault) && state.Audio.Error == null)
        {
            panel.Children.Add(new BrightnessControl("主音量", state.Audio.Volume * 100, value => client.Set("audio.volume.set", "", value), compact: false));
            var row = Actions(panel);
            row.Children.Add(Ui.GlyphButton(state.Audio.Muted ? "\uE767" : "\uE74F", state.Audio.Muted ? "取消输出静音" : "输出静音", async () => await Run(async () => await client.Send("audio.mute.set", value: state.Audio.Muted ? 0 : 1)), state.Audio.Muted ? "DangerButton" : null));
            PlaceButton(row, "主音量", "output-volume", null, "声音");
            if (state.Audio.Devices.Count >= 2) PlaceButton(row, "循环切换输出", "audio-cycle", null, "循环输出", "循环切换 → 控制面");
        }
        else panel.Children.Add(Ui.Notice("当前没有可控制的默认输出设备。"));
        if (state.Input is AudioSnapshot input)
        {
            var mic = Card("麦克风", "\uE720", Theme.Accent2);
            if (input.Error != null) mic.Children.Add(Ui.Notice(input.Error, Theme.Danger));
            foreach (var device in input.Devices) DeviceRow(mic, device.Name, device.IsDefault, async () => await client.Send("audio.input.set", device.Id));
            if (input.Devices.Any(d => d.IsDefault))
            {
                mic.Children.Add(new BrightnessControl("输入音量", input.Volume * 100, value => client.Set("audio.input.volume.set", "", value), compact: false, accent: Theme.Accent2));
                var row = Actions(mic);
                row.Children.Add(Ui.GlyphButton(input.Muted ? "\uE720" : "\uEC54", input.Muted ? "取消麦克风静音" : "麦克风静音", async () => await Run(async () => await client.Send("audio.input.mute.set", value: input.Muted ? 0 : 1)), input.Muted ? "DangerButton" : null));
                PlaceButton(row, "麦克风", "input-volume", null, "麦克风");
            }
        }
        ShowCommsSync(state.CommsSync);
    }
    /// <summary>Built-in "communication device follows default device" switches (replaces CommunicationDeviceSwitcherService).</summary>
    void ShowCommsSync(CommsSyncState? sync)
    {
        var panel = Card("通信设备跟随", "\uE95B", Theme.Accent2);
        panel.Children.Add(Ui.Note("Discord、Teams 等语音软件选「默认」时，用的是 Windows 的「默认通信设备」。打开后，不管在 DeckHand、任务栏还是 SoundSwitch 里切换设备，通信设备都会自动跟过去。"));
        if (sync == null) { panel.Children.Add(Ui.Notice("当前实例没有运行通信设备同步。")); return; }
        CheckBox Toggle(string label, string? device, bool on, string which)
        {
            var box = new CheckBox { IsChecked = on, Margin = new Thickness(0, 10, 0, 0) };
            var text = new StackPanel();
            text.Children.Add(new TextBlock { Text = label, FontSize = 13, Margin = new Thickness(0) });
            text.Children.Add(new TextBlock { Text = device == null ? "当前通信设备：未知" : "当前通信设备：" + device, FontSize = 11.5, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(0, 1, 0, 0), TextTrimming = TextTrimming.CharacterEllipsis });
            box.Content = text;
            box.Click += async (_, _) => await Run(async () => await client.Send("audio.commsync.set", which, box.IsChecked == true ? 1 : 0));
            panel.Children.Add(box);
            return box;
        }
        Toggle("播放：通信设备跟随默认输出", sync.OutputDevice, sync.Output, "output");
        Toggle("录音：通信麦克风跟随默认麦克风", sync.InputDevice, sync.Input, "input");
        if (sync.Error != null) panel.Children.Add(Ui.Notice(sync.Error, Theme.Danger));
        if (sync.ExternalService)
        {
            var notice = Ui.Notice("检测到 CommunicationDeviceSwitcherService 仍已安装。它和这里的功能相同，同时运行不会冲突；确认这里正常后可以在「应用和功能」里卸载它。", Theme.Warn);
            notice.Margin = new Thickness(0, 12, 0, 0);
            panel.Children.Add(notice);
        }
    }
    void ShowDisplays(DeviceState state)
    {
        foreach (var display in state.Displays)
        {
            bool hdr = display.Color.Mode == "HDR";
            var panel = Card(display.Name, "\uE7F4", hdr ? Theme.Warn : Theme.Accent);
            var chips = new WrapPanel { Margin = new Thickness(0, -4, 0, 6) };
            chips.Children.Add(Theme.Chip(display.Color.Mode == "Unknown" ? "色彩未知" : display.Color.Mode, hdr ? Theme.Warn : Theme.Muted));
            chips.Children.Add(Theme.Chip($"{display.Width}×{display.Height}"));
            if (display.BrightnessSupported) chips.Children.Add(Theme.Chip("DDC/CI", Theme.Accent));
            panel.Children.Add(chips);
            if (display.Color.Error != null) panel.Children.Add(Ui.Notice(display.Color.Error));
            var row = new WrapPanel();
            if (hdr && display.Color.SdrPercent is double sdr && display.Color.DevicePath is string target)
            {
                panel.Children.Add(new BrightnessControl("SDR 内容亮度", sdr, value => client.Set("display.sdrWhiteLevel.set", target, value), compact: false, accent: Theme.Warn));
                PlaceButton(row, "SDR 内容亮度", "display-sdr", display.Id, display.Name + " SDR", "SDR 亮度 → 控制面");
            }
            if (display.BrightnessSupported)
            {
                double percent = 100d * (display.Current - display.Minimum) / Math.Max(1, display.Maximum - display.Minimum);
                panel.Children.Add(new BrightnessControl("显示器硬件亮度", percent, value => client.Set("display.brightness.set", display.Id, value), compact: false));
                PlaceButton(row, "硬件亮度", "display-brightness", display.Id, display.Name, "硬件亮度 → 控制面");
            }
            else panel.Children.Add(Ui.Notice(display.Error ?? "当前连接不支持硬件亮度控制"));
            if (row.Children.Count > 0) { row.Margin = new Thickness(0, 10, 0, 0); panel.Children.Add(row); }
        }
    }
    void ShowPhones(DeviceState state)
    {
        bool linked = state.ConnectedBluetoothId != null;
        var panel = Card("蓝牙音频接收", "\uE8EA", Theme.Accent2);
        // Signal path: phone → PC, lit when the audio channel is up.
        var path = new Grid { Margin = new Thickness(0, 2, 0, 12) };
        path.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto }); path.ColumnDefinitions.Add(new ColumnDefinition()); path.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        path.Children.Add(Ui.GlyphTile("\uE8EA", linked ? Theme.Accent2 : Theme.Faint, 40));
        var wire = new Grid { Margin = new Thickness(10, 0, 10, 0) };
        wire.Children.Add(new Line { X1 = 0, X2 = 1, Stretch = Stretch.Fill, VerticalAlignment = VerticalAlignment.Center, Stroke = linked ? Theme.Gradient(Theme.Accent2, Theme.Accent, 0) : Ui.Brush(Theme.LineStrong), StrokeThickness = linked ? 2 : 1.5, StrokeDashArray = linked ? null : new DoubleCollection([3, 3]) });
        var state1 = Theme.Chip(linked ? "音频通道已连接" : "等待连接", linked ? Theme.Accent : Theme.Muted, false); state1.HorizontalAlignment = HorizontalAlignment.Center; state1.Background = Ui.Brush(Theme.Surface); state1.Margin = new Thickness(0);
        wire.Children.Add(state1);
        Grid.SetColumn(wire, 1); path.Children.Add(wire);
        var pc = Ui.GlyphTile("\uE7F8", linked ? Theme.Accent : Theme.Faint, 40); Grid.SetColumn(pc, 2); path.Children.Add(pc);
        panel.Children.Add(path);
        panel.Children.Add(Ui.Note("手机 → 这台电脑。连接后，在手机上播放音乐或播客。"));
        if (state.BluetoothError != null) panel.Children.Add(Ui.Notice(state.BluetoothError, Theme.Danger));
        if (state.Bluetooth.Count == 0) panel.Children.Add(Ui.Notice("未发现可接收音频的手机。请先在 Windows 蓝牙设置中配对。"));
        foreach (var phone in state.Bluetooth)
        {
            bool connected = phone.Id == state.ConnectedBluetoothId;
            var device = Card(phone.Name, "\uE8EA", connected ? Theme.Accent : Theme.Accent2);
            var line = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, -4, 0, 4) };
            line.Children.Add(Theme.Dot(connected ? Theme.Accent : Theme.Faint, 6));
            line.Children.Add(new TextBlock { Text = connected ? "已连接 · 可从手机播放音频" : "已配对 · 可建立音频连接", FontSize = 12, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(4, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center });
            device.Children.Add(line);
            var row = Actions(device);
            row.Children.Add(Ui.GlyphButton(connected ? "\uE711" : "\uE71B", connected ? "断开音频" : linked ? "切换到此手机" : "连接音频", async () => await Run(async () => await client.Send(connected ? "bluetooth.disconnect" : "bluetooth.connect", connected ? null : phone.Id)), connected ? null : "PrimaryButton"));
            PlaceButton(row, "蓝牙音频", "bluetooth", phone.Id, phone.Name);
        }
        if (linked && !state.Bluetooth.Any(p => p.Id == state.ConnectedBluetoothId)) Actions(panel).Children.Add(Ui.GlyphButton("\uE711", "断开当前音频", async () => await Run(async () => await client.Send("bluetooth.disconnect"))));
        var remote = Card("局域网遥控", "\uE704", Theme.Faint);
        var soon = Theme.Chip("即将推出", Theme.Muted, false); soon.HorizontalAlignment = HorizontalAlignment.Left; soon.Margin = new Thickness(0, -4, 0, 8);
        remote.Children.Add(soon);
        remote.Children.Add(Ui.Note("手机遥控界面将在后续版本提供，无需与蓝牙音频同时使用。"));
    }
    void ShowPerformance()
    {
        var panel = Card("实时性能", "\uE9D9");
        var grid = new UniformGrid { Columns = 2 };
        MetricTile Tile(string label, string unit, bool bar, string color)
        {
            var box = new Border { Background = Ui.Brush(Theme.Input), BorderBrush = Ui.Brush(Theme.Line), BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(12), Padding = new Thickness(14, 10, 14, 12), Margin = new Thickness(0, 0, 8, 8) };
            var stack = new StackPanel();
            stack.Children.Add(Theme.Overline(label, Theme.Muted));
            var readout = new StackPanel { Orientation = Orientation.Horizontal };
            var value = new TextBlock { Text = "—", FontFamily = Theme.Numeric, FontWeight = FontWeights.Light, FontSize = 30, Margin = new Thickness(0), TextWrapping = TextWrapping.NoWrap };
            var unitText = new TextBlock { Text = unit, FontFamily = Theme.Numeric, FontSize = 13, Foreground = Ui.Brush(Theme.Faint), Margin = new Thickness(4, 0, 0, 6), VerticalAlignment = VerticalAlignment.Bottom, TextWrapping = TextWrapping.NoWrap };
            readout.Children.Add(value); readout.Children.Add(unitText);
            stack.Children.Add(readout);
            ColumnDefinition? fill = null, rest = null;
            if (bar)
            {
                var meter = new Grid { Height = 5, Margin = new Thickness(0, 6, 0, 0) };
                fill = new ColumnDefinition { Width = new GridLength(0.001, GridUnitType.Star) }; rest = new ColumnDefinition { Width = new GridLength(100, GridUnitType.Star) };
                meter.ColumnDefinitions.Add(fill); meter.ColumnDefinitions.Add(rest);
                var track = new Border { CornerRadius = new CornerRadius(3), Background = Ui.Brush("#1E2738") }; Grid.SetColumnSpan(track, 2); meter.Children.Add(track);
                meter.Children.Add(new Border { CornerRadius = new CornerRadius(3), Background = Theme.Gradient(color, Theme.PairOf(color), 0) });
                stack.Children.Add(meter);
            }
            box.Child = stack; grid.Children.Add(box);
            return new MetricTile(value, unitText, fill, rest);
        }
        var cpu = Tile("CPU", "%", true, Theme.Accent);
        var memory = Tile("MEMORY", "GB", true, Theme.Accent2);
        var down = Tile("DOWNLOAD", "KB/s", false, Theme.Accent);
        var up = Tile("UPLOAD", "KB/s", false, Theme.Accent);
        panel.Children.Add(grid);
        var footer = new TextBlock { Text = "正在采样…", FontFamily = Theme.Mono, FontSize = 11, Foreground = Ui.Brush(Theme.Faint), Margin = new Thickness(0, 4, 0, 4) };
        panel.Children.Add(footer);
        panel.Children.Add(Ui.Note("每 2 秒更新 · 网络为活动接口合计。GPU、显存与磁盘监控尚未开放。"));
        metricsView = new MetricsView(cpu, memory, down, up, footer);
    }
    void ShowActions(DeviceState state)
    {
        var panel = Card("软件与快捷键", "\uE8A5"); if (state.WorkflowError != null) panel.Children.Add(Ui.Notice(state.WorkflowError, Theme.Danger));
        foreach (var action in state.Actions)
        {
            var chips = KeyCaps(action.Shortcut).ToList();
            if (chips.Count == 0) chips.Add(new TextBlock { Text = action.Target, FontFamily = Theme.Mono, FontSize = 11, Foreground = Ui.Brush(Theme.Faint), Margin = new Thickness(0), TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap });
            ItemRow(panel, action.Name, chips, out var row);
            var run = Ui.GlyphButton("\uE768", "执行", async () => await Run(async () => await client.Send("action.run", action.Id)), "PrimaryButton"); run.MinHeight = 30; run.Padding = new Thickness(12, 4, 12, 4);
            row.Children.Add(run);
            row.Children.Add(Pin("快捷操作", "action", action.Id, action.Name));
            var delete = Ui.IconButton("\uE74D", "删除", null, 13); delete.Foreground = Ui.Brush(Theme.Muted); row.Children.Add(delete);
            delete.Click += async (_, _) => { if (MessageBox.Show(this, "删除这个快捷操作？", "DeckHand", MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes) await Run(async () => await client.Send("action.delete", action.Id)); };
        }
        if (state.Actions.Count == 0) panel.Children.Add(Ui.Note("还没有快捷操作。添加常用应用、文件或快捷键。"));
        panel = Ui.Editor(panel, "＋ 添加快捷操作");
        var name = Ui.Field(panel, "名称", "");
        var path = Ui.Field(panel, "程序 / 文件完整路径，或 http(s) 网址", "");
        var pick = Ui.GlyphButton("\uE8E5", "选择文件", () => { var picker = new Microsoft.Win32.OpenFileDialog(); if (picker.ShowDialog(this) == true) { path.Text = picker.FileName; if (string.IsNullOrWhiteSpace(name.Text)) name.Text = System.IO.Path.GetFileNameWithoutExtension(picker.FileName); } }, "GhostButton");
        panel.Children.Add(pick);
        var keys = Ui.Field(panel, "快捷键（可留空；例如 Ctrl+Shift+S；需目标 exe 已运行）", "");
        var save = Ui.GlyphButton("\uE74E", "保存", async () =>
        {
            var action = new SavedAction(Guid.NewGuid().ToString(), name.Text.Trim(), path.Text.Trim(), string.IsNullOrWhiteSpace(keys.Text) ? null : keys.Text.Trim());
            await Run(async () => await client.Send("action.save", action: action));
            OfferPlace("action", action.Id, action.Name);
        }, "PrimaryButton");
        save.Margin = new Thickness(0, 12, 0, 0); panel.Children.Add(save);
    }
    void ShowScenes(DeviceState state)
    {
        var panel = Card("手动场景", "\uE945", "#A88BFF"); if (state.WorkflowError != null) panel.Children.Add(Ui.Notice(state.WorkflowError, Theme.Danger));
        foreach (var scene in state.Scenes)
        {
            ItemRow(panel, scene.Name, [Theme.Chip($"{scene.Steps.Count} 个步骤", "#A88BFF", false)], out var row);
            var run = Ui.GlyphButton("\uE768", "执行场景", async () => await Run(async () => await client.Send("scene.run", scene.Id)), "PrimaryButton"); run.MinHeight = 30; run.Padding = new Thickness(12, 4, 12, 4);
            row.Children.Add(run);
            row.Children.Add(Pin("场景", "scene", scene.Id, scene.Name));
            var delete = Ui.IconButton("\uE74D", "删除", null, 13); delete.Foreground = Ui.Brush(Theme.Muted); row.Children.Add(delete);
            delete.Click += async (_, _) => { if (MessageBox.Show(this, "删除这个场景？", "DeckHand", MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes) await Run(async () => await client.Send("scene.delete", scene.Id)); };
        }
        if (state.Scenes.Count == 0) panel.Children.Add(Ui.Note("保存一组音频与亮度设置，快速切换工作、游戏或休息状态。"));
        panel = Ui.Editor(panel, "＋ 保存当前设置为场景");
        panel.Children.Add(Ui.Note("保存当前已读取的音频与亮度。执行失败会停止后续步骤。"));
        var name = Ui.Field(panel, "场景名称", "");
        var selected = new List<(SavedAction Action, CheckBox Check)>();
        if (state.Actions.Count > 0) panel.Children.Add(Ui.Label("同时运行的快捷操作"));
        foreach (var a in state.Actions) { var check = new CheckBox { Content = a.Name, Margin = new Thickness(0, 4, 0, 4) }; panel.Children.Add(check); selected.Add((a, check)); }
        var save = Ui.GlyphButton("\uE74E", "保存当前状态", async () =>
        {
            var scene = MainWindowScene(name.Text.Trim(), state, selected.Where(e => e.Check.IsChecked == true).Select(e => e.Action));
            await Run(async () => await client.Send("scene.save", scene: scene));
            OfferPlace("scene", scene.Id, scene.Name);
        }, "PrimaryButton");
        save.Margin = new Thickness(0, 12, 0, 0); panel.Children.Add(save);
    }
    static SavedScene MainWindowScene(string name, DeviceState state, IEnumerable<SavedAction> extra)
    {
        var steps = new List<SceneStep>();
        if (state.Audio.Error == null && state.Audio.Devices.FirstOrDefault(d => d.IsDefault) is AudioItem output)
        { steps.Add(new("audio.output.set", output.Id)); steps.Add(new("audio.volume.set", Value: state.Audio.Volume * 100)); steps.Add(new("audio.mute.set", Value: state.Audio.Muted ? 1 : 0)); }
        if (state.Input is AudioSnapshot input && input.Error == null && input.Devices.FirstOrDefault(d => d.IsDefault) is AudioItem mic)
        { steps.Add(new("audio.input.set", mic.Id)); steps.Add(new("audio.input.volume.set", Value: input.Volume * 100)); steps.Add(new("audio.input.mute.set", Value: input.Muted ? 1 : 0)); }
        foreach (var d in state.Displays)
        {
            if (d.BrightnessSupported) steps.Add(new("display.brightness.set", d.Id, 100d * (d.Current - d.Minimum) / Math.Max(1, d.Maximum - d.Minimum)));
            if (d.Color.Mode == "HDR" && d.Color.SdrPercent is double sdr && d.Color.DevicePath is string target) steps.Add(new("display.sdrWhiteLevel.set", target, sdr));
        }
        foreach (var action in extra) steps.Add(new("action.run", action.Id));
        return new(Guid.NewGuid().ToString(), string.IsNullOrWhiteSpace(name) ? "未命名场景" : name, steps);
    }
    void OfferPlace(string kind, string id, string title)
    {
        if (preview) return;
        if (MessageBox.Show(this, "添加到当前控制页？", "DeckHand", MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes)
            PlaceOnDeck(kind, id, title);
    }
    void PlaceOnDeck(string kind, string? target, string title)
    {
        try
        {
            var session = preview ? new DeckSession() : DeckSession.Shared;
            var profile = session.Profile;
            var pageId = session.VisiblePageId is string visible && profile.Pages.Any(p => p.Id == visible) ? visible : profile.HomePageId;
            var page = profile.Pages.Single(p => p.Id == pageId);
            var (width, height) = DeckStore.DefaultSize(kind);
            int columns = DeckStore.ColumnsOf(profile, page);
            width = Math.Min(width, columns);
            var space = DeckStore.FindSpace(page, columns, width, height) ?? throw new InvalidOperationException("当前控制页没有空位。");
            var widget = new DeckWidget(Guid.NewGuid().ToString(), kind, title, space.X, space.Y, width, height, target);
            session.Commit(DeckStore.UpdateWidget(profile, page.Id, widget), profile);
            Status("已放到控制面");
        }
        catch (Exception ex) { Status(ex.Message, true); }
    }
    async Task SampleMetrics()
    {
        if (sampling || metricsView == null) return; sampling = true; var view = metricsView;
        try
        {
            var reply = await client.Send("metrics.get"); var m = reply.Metrics;
            if (m == null) { view.Footer.Text = "采样不可用"; return; }
            if (m.Error != null) { view.Footer.Text = m.Error; return; }
            static void SetBar(MetricTile tile, double percent)
            {
                if (tile.Fill == null || tile.Rest == null) return;
                percent = Math.Clamp(percent, 0, 100);
                tile.Fill.Width = new GridLength(Math.Max(0.001, percent), GridUnitType.Star); tile.Rest.Width = new GridLength(Math.Max(0.001, 100 - percent), GridUnitType.Star);
            }
            if (m.CpuPercent is double cpu) { view.Cpu.Value.Text = cpu.ToString("F1"); SetBar(view.Cpu, cpu); } else view.Cpu.Value.Text = "…";
            view.Memory.Value.Text = (m.MemoryUsed / 1073741824d).ToString("F1");
            view.Memory.Unit.Text = $"/ {m.MemoryTotal / 1073741824d:F0} GB";
            SetBar(view.Memory, m.MemoryTotal > 0 ? 100d * m.MemoryUsed / m.MemoryTotal : 0);
            view.Down.Value.Text = m.ReceiveBytesPerSecond is double rx ? (rx / 1024).ToString("F1") : "…";
            view.Up.Value.Text = m.SendBytesPerSecond is double tx ? (tx / 1024).ToString("F1") : "…";
            view.Footer.Text = $"SAMPLED {m.ObservedAt.ToLocalTime():HH:mm:ss}";
        }
        catch (Exception ex) { view.Footer.Text = "采样失败：" + ex.Message; }
        finally { sampling = false; }
    }
}
