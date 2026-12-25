using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace DeskControl;
public sealed class StudioWindow : Window
{
    readonly HostClient client;
    readonly ConfigurationStore configuration;
    readonly string windowKey;
    readonly WrapPanel cards = new();
    readonly StackPanel sidebar = new();
    readonly List<Button> navButtons = [];
    readonly TextBlock pageTitle = new() { FontSize = 24, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 4) };
    readonly TextBlock pageSubtitle = new() { FontSize = 12, Foreground = Ui.Brush("#A5B5C8"), Margin = new Thickness(0, 0, 0, 16) };
    readonly TextBlock status = new() { FontSize = 11, Foreground = Ui.Brush("#A5B5C8") };
    readonly string[] titles = ["音频", "显示器", "快捷操作", "手机与设备", "性能", "场景"];
    readonly string[] descriptions = ["选择声音去向，随时调整音量。", "独立调整每一块屏幕。", "把常用操作放在触手可及的位置。", "接收手机声音，管理连接。", "查看电脑当前的运行状态。", "一键切换你保存的设备设置。"];
    readonly System.Windows.Threading.DispatcherTimer syncTimer = new() { Interval = TimeSpan.FromMilliseconds(400) };
    readonly System.Windows.Threading.DispatcherTimer saveTimer = new() { Interval = TimeSpan.FromMilliseconds(500) };
    readonly System.Windows.Threading.DispatcherTimer metricsTimer = new() { Interval = TimeSpan.FromSeconds(2) };
    readonly bool preview;
    StateEnvelope? pendingState;
    ScrollViewer? pageScroll;
    TextBlock? metricsText;
    bool closed, reading, ready, busy, sampling;
    int section, renderVersion;
    ColumnDefinition sidebarColumn = new();
    public string WindowKey => windowKey;
    public StudioWindow(HostClient client, bool preview = false, string windowKey = "studio", int section = 0)
    {
        this.client = client; this.preview = preview; this.windowKey = windowKey; this.section = Math.Clamp(section, 0, 5);
        configuration = new(HostRuntime.DataDirectory, windowKey);
        Title = "Desk Control · 工作室"; Width = 880; Height = 680; MinWidth = 380; MinHeight = 360;
        Content = Build();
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
            if (section is 2 or 5) { status.Text = "主机状态已更新；刷新可载入（会清空未保存表单）"; return; }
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
        Background = Ui.Brush("#10151D"); Foreground = Ui.Brush("#EDF3FA"); FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI"); FontSize = 13;
        var root = new Grid { Background = Background };
        root.ColumnDefinitions.Add(sidebarColumn); root.ColumnDefinitions.Add(new ColumnDefinition());
        sidebar.Background = Ui.Brush("#141C27");
        sidebar.Children.Add(new TextBlock { Text = "工作室", FontSize = 18, FontWeight = FontWeights.SemiBold, Margin = new Thickness(18, 22, 12, 4), Foreground = Ui.Brush("#79E2C5") });
        sidebar.Children.Add(new TextBlock { Text = "设备与场景库", FontSize = 11, Foreground = Ui.Brush("#A5B5C8"), Margin = new Thickness(18, 0, 12, 20) });
        var icons = new[] { "\uE767", "\uE7F4", "\uE8A5", "\uE8EA", "\uE9D9", "\uE945" };
        for (int i = 0; i < 6; i++)
        {
            int index = i;
            var button = new Button { Content = new StackPanel { Orientation = Orientation.Horizontal, Children = { Ui.Glyph(icons[i], 14), new TextBlock { Text = titles[i], Margin = new Thickness(10, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center } } }, HorizontalContentAlignment = HorizontalAlignment.Left, Margin = new Thickness(10, 3, 10, 3), Padding = new Thickness(12, 10, 8, 10), BorderThickness = new Thickness(0) };
            button.Click += async (_, _) => { section = index; Highlight(); if (ready) { ScheduleSave(); await Render(); } };
            navButtons.Add(button); sidebar.Children.Add(button);
        }
        var sidebarScroll = new ScrollViewer { Content = sidebar, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        root.Children.Add(sidebarScroll);
        var body = new DockPanel { Margin = new Thickness(16, 16, 16, 10) }; Grid.SetColumn(body, 1); root.Children.Add(body);
        var toolbar = new DockPanel { Margin = new Thickness(0, 0, 0, 12) };
        var tools = new StackPanel { Orientation = Orientation.Horizontal }; DockPanel.SetDock(tools, Dock.Right); toolbar.Children.Add(tools);
        Ui.Add(tools, "刷新", async () => await Render());
        Ui.Add(tools, "打开控制面", () => App.ShowControl(client));
        DockPanel.SetDock(toolbar, Dock.Top); body.Children.Add(toolbar);
        DockPanel.SetDock(status, Dock.Bottom); status.Margin = new Thickness(0, 10, 0, 0); body.Children.Add(status);
        var stack = new StackPanel(); stack.Children.Add(pageTitle); stack.Children.Add(pageSubtitle); stack.Children.Add(cards);
        pageScroll = new ScrollViewer { Content = stack, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        pageScroll.SizeChanged += (_, _) => ResizeCards();
        pageScroll.ScrollChanged += (_, e) => { if (e.ViewportWidthChange != 0) ResizeCards(); };
        body.Children.Add(pageScroll);
        root.SizeChanged += (_, _) => ResizeShell(root.ActualWidth);
        Highlight(); return root;
    }
    void Highlight()
    {
        pageTitle.Text = titles[section]; pageSubtitle.Text = descriptions[section] + (preview ? "  ·  演示数据" : "");
        Title = "Desk Control · " + titles[section];
        for (int i = 0; i < navButtons.Count; i++) navButtons[i].Background = Ui.Brush(i == section ? "#26473F" : "#141C27");
        ResizeShell(ActualWidth);
    }
    void ResizeShell(double width)
    {
        bool wide = width >= 780;
        sidebarColumn.Width = new GridLength(wide ? 184 : 0);
        sidebar.Visibility = wide ? Visibility.Visible : Visibility.Collapsed;
        ResizeCards();
    }
    void ResizeCards()
    {
        double available = Math.Max(260, pageScroll?.ViewportWidth > 0 ? pageScroll.ViewportWidth : pageScroll?.ActualWidth > 0 ? pageScroll.ActualWidth : ActualWidth - 48);
        double width = available >= 740 ? (available / 2) - 12 : available - 12;
        foreach (FrameworkElement c in cards.Children) c.Width = width;
    }
    StackPanel Card(string title) { var panel = Ui.Card(cards, title); ResizeCards(); return panel; }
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
        section = s.Page; Highlight();
        if (configuration.LoadError != null) status.Text = "配置无法读取，使用默认布局";
    }
    void Save()
    {
        try { var r = WindowState == WindowState.Normal ? new Rect(Left, Top, Width, Height) : RestoreBounds; configuration.Save(new(1, r.Left, r.Top, r.Width, r.Height, section)); }
        catch (Exception ex) { HostRuntime.Log("Window settings save failed: " + ex.GetType().Name); }
    }
    async Task Run(Func<Task> action)
    {
        if (busy) return; busy = true; cards.IsEnabled = false; status.Text = "正在应用，请稍候…";
        string? failure = null;
        try { await action(); status.Text = "已完成"; }
        catch (Exception ex) { failure = ex.Message; }
        finally { busy = false; cards.IsEnabled = true; }
        if (failure == null) await Render();
        if (failure != null) status.Text = failure;
    }
    public async Task InitializePreview() { ready = true; await Render(); }
    public void VerifyPreviewLayout()
    {
        if (!preview) throw new InvalidOperationException("仅供模拟布局检查");
        Ui.VerifySliders(cards, pageScroll!.ViewportWidth);
    }
    async Task Render(StateEnvelope? supplied = null)
    {
        metricsTimer.Stop(); metricsText = null;
        int version = ++renderVersion;
        status.Text = "正在读取主机状态…";
        try
        {
            DeviceState state;
            if (supplied != null) state = supplied.Devices;
            else { reading = true; try { state = await client.Refresh(); } finally { reading = false; } }
            if (version != renderVersion || closed) return;
            cards.Children.Clear();
            status.Text = $"● 已连接  ·  更新于 {client.State?.ObservedAt.ToLocalTime():HH:mm:ss}";
            if (section == 0) ShowAudio(state);
            if (section == 1) ShowDisplays(state);
            if (section == 2) ShowActions(state);
            if (section == 3) ShowPhones(state);
            if (section == 4)
            {
                var panel = Card("实时性能"); metricsText = new TextBlock { Text = "正在采样…" }; panel.Children.Add(metricsText);
                panel.Children.Add(Ui.Note("每 2 秒更新 · 网络为活动接口合计。\nGPU、显存与磁盘监控尚未开放。"));
                if (!preview) { await SampleMetrics(); metricsTimer.Start(); }
            }
            if (section == 5) ShowScenes(state);
        }
        catch (Exception ex)
        {
            if (version != renderVersion) return;
            cards.Children.Clear(); Ui.Text(Card("主机状态不可用"), ex.Message); status.Text = "离线或请求超时；不会自动重放操作，请重连后刷新";
        }
    }
    void ShowAudio(DeviceState state)
    {
        var panel = Card("音频输出");
        if (state.Audio.Error != null) Ui.Text(panel, state.Audio.Error);
        foreach (var device in state.Audio.Devices)
        {
            var button = new Button { Content = new TextBlock { Text = (device.IsDefault ? "●  " : "○  ") + device.Name }, HorizontalContentAlignment = HorizontalAlignment.Left, Style = (Style)FindResource(device.IsDefault ? "PrimaryButton" : typeof(Button)) };
            button.Click += async (_, _) => { if (!device.IsDefault) await Run(async () => await client.Send("audio.output.set", device.Id)); };
            panel.Children.Add(button);
            if (!device.IsDefault) PlaceButton(panel, "切换音频输出", "audio-device", device.Id, device.Name);
        }
        if (state.Audio.Devices.Any(d => d.IsDefault) && state.Audio.Error == null)
        {
            panel.Children.Add(new BrightnessControl("主音量", state.Audio.Volume * 100, value => client.Set("audio.volume.set", "", value)));
            PlaceButton(panel, "主音量", "output-volume", null, "声音");
        }
        else panel.Children.Add(Ui.Note("当前没有可控制的默认输出设备。"));
        if (state.Audio.Error == null && state.Audio.Devices.Any(d => d.IsDefault)) Ui.Add(panel, state.Audio.Muted ? "取消输出静音" : "输出静音", async () => await Run(async () => await client.Send("audio.mute.set", value: state.Audio.Muted ? 0 : 1)));
        if (state.Input is AudioSnapshot input)
        {
            var mic = Card("麦克风");
            if (input.Error != null) Ui.Text(mic, input.Error);
            foreach (var device in input.Devices) { var b = Ui.Add(mic, (device.IsDefault ? "●  " : "○  ") + device.Name, async () => await Run(async () => await client.Send("audio.input.set", device.Id))); b.IsEnabled = !device.IsDefault; b.HorizontalAlignment = HorizontalAlignment.Stretch; }
            if (input.Devices.Any(d => d.IsDefault))
            {
                mic.Children.Add(new BrightnessControl("输入音量", input.Volume * 100, value => client.Set("audio.input.volume.set", "", value)));
                Ui.Add(mic, input.Muted ? "取消麦克风静音" : "麦克风静音", async () => await Run(async () => await client.Send("audio.input.mute.set", value: input.Muted ? 0 : 1)));
                PlaceButton(mic, "麦克风", "input-volume", null, "麦克风");
            }
        }
    }
    void ShowDisplays(DeviceState state)
    {
        foreach (var display in state.Displays)
        {
            var panel = Card(display.Name); panel.Children.Add(Ui.Note($"{(display.Color.Mode == "Unknown" ? "色彩状态未知" : display.Color.Mode)}   ·   {display.Width} × {display.Height}"));
            if (display.Color.Error != null) Ui.Text(panel, display.Color.Error);
            if (display.Color.Mode == "HDR" && display.Color.SdrPercent is double sdr && display.Color.DevicePath is string target)
            {
                panel.Children.Add(new BrightnessControl("SDR 内容亮度", sdr, value => client.Set("display.sdrWhiteLevel.set", target, value)));
                PlaceButton(panel, "SDR 内容亮度", "display-sdr", display.Id, display.Name + " SDR");
            }
            if (display.BrightnessSupported)
            {
                double percent = 100d * (display.Current - display.Minimum) / Math.Max(1, display.Maximum - display.Minimum);
                panel.Children.Add(new BrightnessControl("显示器硬件亮度", percent, value => client.Set("display.brightness.set", display.Id, value)));
                PlaceButton(panel, "硬件亮度", "display-brightness", display.Id, display.Name);
            }
            else Ui.Text(panel, display.Error ?? "当前连接不支持硬件亮度控制");
        }
    }
    void ShowPhones(DeviceState state)
    {
        var panel = Card("蓝牙音频接收");
        panel.Children.Add(Ui.Note("手机 → 这台电脑\n连接后，在手机上播放音乐或播客。"));
        Ui.Text(panel, state.ConnectedBluetoothId != null ? "● 音频通道已连接" : "○ 等待连接");
        if (state.BluetoothError != null) Ui.Text(panel, state.BluetoothError);
        if (state.Bluetooth.Count == 0) panel.Children.Add(Ui.Note("未发现可接收音频的手机。请先在 Windows 蓝牙设置中配对。"));
        foreach (var phone in state.Bluetooth)
        {
            bool connected = phone.Id == state.ConnectedBluetoothId;
            var device = Card(phone.Name); device.Children.Add(Ui.Note(connected ? "已连接 · 可从手机播放音频" : "已配对 · 可建立音频连接"));
            var button = Ui.Add(device, connected ? "断开音频" : state.ConnectedBluetoothId != null ? "切换到此手机" : "连接音频", async () => await Run(async () => await client.Send(connected ? "bluetooth.disconnect" : "bluetooth.connect", connected ? null : phone.Id)));
            if (!connected) button.Style = (Style)FindResource("PrimaryButton");
            PlaceButton(device, "蓝牙音频", "bluetooth", phone.Id, phone.Name);
        }
        if (state.ConnectedBluetoothId != null && !state.Bluetooth.Any(p => p.Id == state.ConnectedBluetoothId)) Ui.Add(panel, "断开当前音频", async () => await Run(async () => await client.Send("bluetooth.disconnect")));
        var remote = Card("局域网遥控"); remote.Children.Add(Ui.Note("尚未开放\n手机遥控界面将在后续版本提供，无需与蓝牙音频同时使用。"));
    }
    void ShowActions(DeviceState state)
    {
        var panel = Card("软件与快捷键"); if (state.WorkflowError != null) Ui.Text(panel, state.WorkflowError);
        foreach (var action in state.Actions)
        {
            Ui.Text(panel, action.Name + (action.Shortcut == null ? "" : " · " + action.Shortcut));
            var row = new WrapPanel(); panel.Children.Add(row);
            Ui.Add(row, "执行", async () => await Run(async () => await client.Send("action.run", action.Id)));
            PlaceButton(row, "放到控制面", "action", action.Id, action.Name);
            var more = new Button { Content = "⋯", MinWidth = 36 }; row.Children.Add(more);
            more.Click += async (_, _) => { if (MessageBox.Show(this, "删除这个快捷操作？", "Desk Control", MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes) await Run(async () => await client.Send("action.delete", action.Id)); };
        }
        if (state.Actions.Count == 0) panel.Children.Add(Ui.Note("还没有快捷操作。添加常用应用、文件或快捷键。"));
        panel = Ui.Editor(panel, "＋ 添加快捷操作");
        var name = new TextBox { Margin = new Thickness(4) }; Ui.Text(panel, "名称"); panel.Children.Add(name);
        var path = new TextBox { Margin = new Thickness(4) }; Ui.Text(panel, "程序 / 文件完整路径，或 http(s) 网址"); panel.Children.Add(path);
        Ui.Add(panel, "选择文件", () => { var picker = new Microsoft.Win32.OpenFileDialog(); if (picker.ShowDialog(this) == true) { path.Text = picker.FileName; if (string.IsNullOrWhiteSpace(name.Text)) name.Text = System.IO.Path.GetFileNameWithoutExtension(picker.FileName); } });
        var keys = new TextBox { Margin = new Thickness(4) }; Ui.Text(panel, "快捷键（可留空；例如 Ctrl+Shift+S；需目标 exe 已运行）"); panel.Children.Add(keys);
        Ui.Add(panel, "保存", async () =>
        {
            var action = new SavedAction(Guid.NewGuid().ToString(), name.Text.Trim(), path.Text.Trim(), string.IsNullOrWhiteSpace(keys.Text) ? null : keys.Text.Trim());
            await Run(async () => await client.Send("action.save", action: action));
            OfferPlace("action", action.Id, action.Name);
        });
    }
    void ShowScenes(DeviceState state)
    {
        var panel = Card("手动场景"); if (state.WorkflowError != null) Ui.Text(panel, state.WorkflowError);
        foreach (var scene in state.Scenes)
        {
            Ui.Text(panel, $"{scene.Name} · {scene.Steps.Count} 个步骤");
            var row = new WrapPanel(); panel.Children.Add(row);
            Ui.Add(row, "执行场景", async () => await Run(async () => await client.Send("scene.run", scene.Id)));
            PlaceButton(row, "放到控制面", "scene", scene.Id, scene.Name);
            var more = new Button { Content = "⋯", MinWidth = 36 }; row.Children.Add(more);
            more.Click += async (_, _) => { if (MessageBox.Show(this, "删除这个场景？", "Desk Control", MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes) await Run(async () => await client.Send("scene.delete", scene.Id)); };
        }
        if (state.Scenes.Count == 0) panel.Children.Add(Ui.Note("保存一组音频与亮度设置，快速切换工作、游戏或休息状态。"));
        panel = Ui.Editor(panel, "＋ 保存当前设置为场景");
        panel.Children.Add(Ui.Note("保存当前已读取的音频与亮度。执行失败会停止后续步骤。"));
        var name = new TextBox { Margin = new Thickness(4) }; Ui.Text(panel, "场景名称"); panel.Children.Add(name);
        var selected = new List<(SavedAction Action, CheckBox Check)>();
        foreach (var a in state.Actions) { var check = new CheckBox { Content = a.Name, Margin = new Thickness(4) }; panel.Children.Add(check); selected.Add((a, check)); }
        Ui.Add(panel, "保存当前状态", async () =>
        {
            var scene = MainWindowScene(name.Text.Trim(), state, selected.Where(e => e.Check.IsChecked == true).Select(e => e.Action));
            await Run(async () => await client.Send("scene.save", scene: scene));
            OfferPlace("scene", scene.Id, scene.Name);
        });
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
    void PlaceButton(Panel panel, string label, string kind, string? target, string title) =>
        Ui.Add(panel, "放到控制面", () => PlaceOnDeck(kind, target, title)).ToolTip = label;
    void OfferPlace(string kind, string id, string title)
    {
        if (preview) return;
        if (MessageBox.Show(this, "添加到当前控制页？", "Desk Control", MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes)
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
            status.Text = "已放到控制面";
        }
        catch (Exception ex) { status.Text = ex.Message; }
    }
    async Task SampleMetrics()
    {
        if (sampling || metricsText == null) return; sampling = true; var target = metricsText;
        try
        {
            var reply = await client.Send("metrics.get"); var m = reply.Metrics;
            if (m == null) target.Text = "采样不可用";
            else if (m.Error != null) target.Text = m.Error;
            else target.Text = $"CPU：{(m.CpuPercent is double cpu ? cpu.ToString("F1") + "%" : "预热中")}\n内存：{m.MemoryUsed / 1073741824d:F1} / {m.MemoryTotal / 1073741824d:F1} GB\n下载：{(m.ReceiveBytesPerSecond is double rx ? (rx / 1024).ToString("F1") + " KB/s" : "预热中")}\n上传：{(m.SendBytesPerSecond is double tx ? (tx / 1024).ToString("F1") + " KB/s" : "预热中")}\n{m.ObservedAt.ToLocalTime():HH:mm:ss}";
        }
        catch (Exception ex) { target.Text = "采样失败：" + ex.Message; }
        finally { sampling = false; }
    }
}
