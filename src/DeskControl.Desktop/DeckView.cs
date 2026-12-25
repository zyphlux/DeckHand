using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;

namespace DeskControl;
public partial class MainWindow
{
    DeckSession deckSession = null!;
    DeckProfile deck = null!, editBase = null!;
    string deckPageId = "";
    string? selectedWidgetId;
    bool deckEditing, generated;
    readonly StackPanel deckRoot = new();
    readonly Canvas deckCanvas = new() { Background = Brushes.Transparent, AllowDrop = true };
    readonly List<(DeckWidget Widget, Border View)> deckViews = [];
    DeviceState? deckState;
    readonly System.Windows.Threading.DispatcherTimer deckTimer = new() { Interval = TimeSpan.FromSeconds(2) };
    readonly List<TextBlock> deckClocks = [];
    readonly List<TextBlock> deckPerformance = [];
    bool deckSampling;
    double deckCell = 140;
    const double DeckRow = 96;
    DeckPage CurrentDeckPage => deck.Pages.Single(p => p.Id == deckPageId);
    int PageColumns => DeckStore.ColumnsOf(deck, CurrentDeckPage);
    bool HasDeckPendingWork()
    {
        static bool Pending(DependencyObject node)
        {
            if (node is BrightnessControl brightness && brightness.HasPendingWork) return true;
            return LogicalTreeHelper.GetChildren(node).OfType<DependencyObject>().Any(Pending);
        }
        return Pending(deckRoot);
    }
    void InitializeDeck()
    {
        deckSession = preview ? new DeckSession() : DeckSession.Shared;
        deck = deckSession.Profile; editBase = deck;
        deckPageId = initialDeckPageId != null && deck.Pages.Any(p => p.Id == initialDeckPageId) ? initialDeckPageId : deck.HomePageId;
        deckSession.Changed += DeckChanged;
        deckTimer.Tick += async (_, _) => await TickDeck();
        Closed += (_, _) => { deckSession.Changed -= DeckChanged; deckTimer.Stop(); };
        deckCanvas.DragOver += (_, e) => { if (deckEditing && e.Data.GetDataPresent(DataFormats.StringFormat)) e.Effects = DragDropEffects.Copy; e.Handled = true; };
        deckCanvas.Drop += (_, e) =>
        {
            if (!deckEditing || e.Data.GetData(DataFormats.StringFormat) is not string kind || !DeckStore.Kinds.Contains(kind)) return;
            var point = e.GetPosition(deckCanvas);
            _ = AddWidgetOfKind(kind, (int)Math.Floor(point.X / Math.Max(1, deckCell)), (int)Math.Floor(point.Y / DeckRow));
        };
    }
    void DeckChanged()
    {
        if (closed) return;
        if (deckEditing) { ShowStatus("布局已在其他窗口更新；当前草稿保留。", true); return; }
        deck = deckSession.Profile;
        if (!deck.Pages.Any(p => p.Id == deckPageId)) deckPageId = deck.HomePageId;
        if (deckState != null) ShowDeck(deckState);
    }
    void MaybeGenerate(DeviceState state)
    {
        if (generated || preview || deckSession.HasSavedFile || deckEditing) return;
        generated = true;
        var next = DeckStore.CreateFromDevices(state);
        deckSession.AdoptUnsaved(next);
        deck = next; editBase = next; deckPageId = next.HomePageId;
    }
    void ShowDeck(DeviceState state)
    {
        MaybeGenerate(state);
        deckState = state; deckRoot.Children.Clear(); deckViews.Clear(); deckClocks.Clear(); deckPerformance.Clear(); deckCanvas.Children.Clear(); deckTimer.Stop();
        deckSession.VisiblePageId = deckPageId;
        Title = "Desk Control · " + CurrentDeckPage.Name;
        RefreshPageStrip(state);
        palette.Visibility = deckEditing ? Visibility.Visible : Visibility.Collapsed;
        if (deckEditing) BuildPalette(); else paletteItems.Children.Clear();
        UpdateInspectorLayout();
        if (deckSession.Error != null) deckRoot.Children.Add(Ui.Note("主页配置读取失败；原文件已保留，当前展示默认布局。"));
        if (CurrentDeckPage.Widgets.Count == 0) deckRoot.Children.Add(Ui.Note(deckEditing ? "空白页。从下方模块库拖入，或点击一种模块。" : "这一页还是空的。点右上角编辑，把常用控制放进来。"));
        deckRoot.Children.Add(deckCanvas);
        foreach (var widget in CurrentDeckPage.Widgets) BuildWidget(widget, state);
        ResizeDeck();
        if (deckEditing) FillInspector();
        if (!preview && !deckEditing) deckTimer.Start();
    }
    void UpdateInspectorLayout()
    {
        double width = pageScroll?.ActualWidth > 0 ? pageScroll.ActualWidth : ActualWidth;
        bool open = deckEditing && width >= 560;
        inspectorColumn.Width = open ? new GridLength(240) : new GridLength(0);
        inspector.Visibility = open ? Visibility.Visible : Visibility.Collapsed;
    }
    void RefreshPageStrip(DeviceState state)
    {
        if (pageStrip == null) return;
        pageStrip.Children.Clear();
        var ordered = deck.Pages.OrderBy(p => p.Position).ToList();
        int index = ordered.FindIndex(p => p.Id == deckPageId);
        var prev = Ui.Button("‹", () => FlipDeck(-1)); prev.IsEnabled = index > 0; prev.MinWidth = 32; pageStrip.Children.Add(prev);
        foreach (var page in ordered)
        {
            var label = (page.Id == deck.HomePageId ? "⌂ " : "") + page.Name;
            var b = Ui.Button(label, () => { deckPageId = page.Id; selectedWidgetId = null; ShowDeck(state); });
            if (page.Id == deckPageId) b.Style = (Style)FindResource("PrimaryButton");
            pageStrip.Children.Add(b);
        }
        var next = Ui.Button("›", () => FlipDeck(1)); next.IsEnabled = index < ordered.Count - 1; next.MinWidth = 32; pageStrip.Children.Add(next);
        if (deckEditing)
        {
            Ui.Add(pageStrip, "＋ 页面", () => AddDeckPage(1));
            Ui.Add(pageStrip, "页面设置", EditDeckPage);
            var save = Ui.Add(pageStrip, "保存", () =>
            {
                try { deckSession.Commit(deck, editBase); deckEditing = false; selectedWidgetId = null; ShowDeck(state); ShowStatus("布局已保存"); }
                catch (Exception ex) { ShowStatus(ex.Message, true); }
            });
            save.Style = (Style)FindResource("PrimaryButton");
            Ui.Add(pageStrip, "取消", () => { deckEditing = false; selectedWidgetId = null; deck = deckSession.Profile; if (!deck.Pages.Any(p => p.Id == deckPageId)) deckPageId = deck.HomePageId; ShowDeck(state); });
        }
        else if (deckPageId != deck.HomePageId) Ui.Add(pageStrip, "回到主页", () => { deckPageId = deck.HomePageId; ShowDeck(state); });
    }
    void FlipDeck(int delta)
    {
        if (deckState == null) return;
        var list = deck.Pages.OrderBy(p => p.Position).ToList(); int index = list.FindIndex(p => p.Id == deckPageId), next = Math.Clamp(index + delta, 0, list.Count - 1);
        if (index == next) return; deckPageId = list[next].Id; selectedWidgetId = null; ShowDeck(deckState);
        var movement = new TranslateTransform(); deckCanvas.RenderTransform = movement;
        movement.BeginAnimation(TranslateTransform.XProperty, new DoubleAnimation(delta * 24, 0, TimeSpan.FromMilliseconds(160)));
    }
    void ResizeDeck()
    {
        if (deck == null) return;
        double width = Math.Max(260, pageScroll?.ViewportWidth > 0 ? pageScroll.ViewportWidth : pageScroll?.ActualWidth > 0 ? pageScroll.ActualWidth : ActualWidth - 48);
        int columns = PageColumns;
        deckCell = width / columns; deckCanvas.Width = width;
        deckCanvas.Height = Math.Max(deckEditing ? 4 : 2, CurrentDeckPage.Widgets.Select(w => w.Y + w.Height).DefaultIfEmpty(2).Max() + (deckEditing ? 1 : 0)) * DeckRow;
        if (deckEditing)
        {
            var drawing = new DrawingGroup(); using (var context = drawing.Open()) { var pen = new Pen(Ui.Brush("#2B3B4F"), 1); context.DrawRectangle(Brushes.Transparent, null, new Rect(0, 0, deckCell, DeckRow)); context.DrawLine(pen, new Point(0, 0), new Point(deckCell, 0)); context.DrawLine(pen, new Point(0, 0), new Point(0, DeckRow)); }
            deckCanvas.Background = new DrawingBrush(drawing) { TileMode = TileMode.Tile, ViewportUnits = BrushMappingMode.Absolute, Viewport = new Rect(0, 0, deckCell, DeckRow), Stretch = Stretch.Fill };
        }
        else deckCanvas.Background = Brushes.Transparent;
        foreach (var (widget, view) in deckViews)
        {
            Canvas.SetLeft(view, widget.X * deckCell); Canvas.SetTop(view, widget.Y * DeckRow);
            view.Width = Math.Max(20, widget.Width * deckCell - 10); view.Height = widget.Height * DeckRow - 10;
        }
    }
    void BuildWidget(DeckWidget widget, DeviceState state)
    {
        var grid = new Grid(); grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto }); grid.RowDefinitions.Add(new RowDefinition());
        bool selected = deckEditing && widget.Id == selectedWidgetId;
        var accent = Ui.Brush(Ui.Accent(widget.Accent));
        var border = new Border
        {
            Child = grid, CornerRadius = new CornerRadius(12), Background = Ui.Brush("#1B2330"),
            BorderBrush = deckEditing ? accent : Ui.Brush("#303D4E"),
            BorderThickness = new Thickness(selected ? 2 : 1),
            Padding = new Thickness(10), ClipToBounds = true,
            Tag = widget.Id
        };
        var stripe = new Border { Width = 3, Background = accent, CornerRadius = new CornerRadius(2), HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(-10, -10, 0, -10) };
        grid.Children.Add(stripe);
        var title = new TextBlock { Text = widget.Title, FontWeight = FontWeights.SemiBold, Foreground = accent, Margin = new Thickness(8, 0, 0, 6) };
        if (deckEditing)
        {
            var header = new Grid(); header.ColumnDefinitions.Add(new ColumnDefinition()); header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            var move = new Thumb { Cursor = Cursors.SizeAll, ToolTip = "拖动标题移动模块" };
            var template = new ControlTemplate(typeof(Thumb)); var visual = new FrameworkElementFactory(typeof(Border)); visual.SetValue(Border.BackgroundProperty, Brushes.Transparent); template.VisualTree = visual; move.Template = template;
            header.Children.Add(move); title.IsHitTestVisible = false; header.Children.Add(title);
            var edit = new Button { Content = "⋯", Padding = new Thickness(5, 0, 5, 0), MinHeight = 24, Margin = new Thickness(2, 0, 0, 0) };
            Grid.SetColumn(edit, 1); header.Children.Add(edit);
            edit.Click += (_, _) => { selectedWidgetId = widget.Id; ShowDeck(state); };
            grid.Children.Add(header);
            double dx = 0, dy = 0; move.DragStarted += (_, _) => { dx = 0; dy = 0; };
            move.DragDelta += (_, e) => { dx += e.HorizontalChange; dy += e.VerticalChange; Canvas.SetLeft(border, widget.X * deckCell + dx); Canvas.SetTop(border, widget.Y * DeckRow + dy); };
            move.DragCompleted += (_, e) => { if (!e.Canceled) MoveWidget(widget, dx, dy, false); else ResizeDeck(); };
            var resize = new Thumb { Width = 18, Height = 18, HorizontalAlignment = HorizontalAlignment.Right, VerticalAlignment = VerticalAlignment.Bottom, Cursor = Cursors.SizeNWSE, ToolTip = "拖动调整模块大小" };
            var gripTemplate = new ControlTemplate(typeof(Thumb)); var grip = new FrameworkElementFactory(typeof(Border));
            grip.SetValue(Border.BackgroundProperty, Brushes.Transparent); grip.SetValue(Border.WidthProperty, 18d); grip.SetValue(Border.HeightProperty, 18d);
            gripTemplate.VisualTree = grip; resize.Template = gripTemplate;
            Grid.SetRow(resize, 1); Panel.SetZIndex(resize, 2); grid.Children.Add(resize);
            double dw = 0, dh = 0; resize.DragStarted += (_, _) => { dw = 0; dh = 0; };
            resize.DragDelta += (_, e) => { dw += e.HorizontalChange; dh += e.VerticalChange; border.Width = Math.Max(40, widget.Width * deckCell - 10 + dw); border.Height = Math.Max(40, widget.Height * DeckRow - 10 + dh); };
            resize.DragCompleted += (_, e) => { if (!e.Canceled) MoveWidget(widget, dw, dh, true); else ResizeDeck(); };
            border.MouseLeftButtonUp += (_, e) => { if (e.OriginalSource == border || e.OriginalSource == stripe) { selectedWidgetId = widget.Id; ShowDeck(state); } };
        }
        else grid.Children.Add(title);
        var body = new StackPanel { Margin = new Thickness(8, 0, 0, 0) };
        var scroll = new ScrollViewer { Content = body, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled, IsEnabled = !deckEditing };
        Grid.SetRow(scroll, 1); grid.Children.Add(scroll);
        WidgetContent(body, widget, state, border);
        deckViews.Add((widget, border)); deckCanvas.Children.Add(border);
    }
    void MoveWidget(DeckWidget widget, double dx, double dy, bool resize)
    {
        int columns = PageColumns;
        int x = (int)Math.Round(dx / deckCell), y = (int)Math.Round(dy / DeckRow);
        var next = resize
            ? widget with { Width = Math.Clamp(widget.Width + x, 1, columns - widget.X), Height = Math.Clamp(widget.Height + y, 1, Math.Min(6, 24 - widget.Y)) }
            : widget with { X = Math.Clamp(widget.X + x, 0, columns - widget.Width), Y = Math.Clamp(widget.Y + y, 0, 24 - widget.Height) };
        try { deck = DeckStore.UpdateWidget(deck, deckPageId, next); ShowStatus("布局草稿已更新，点击保存应用。"); }
        catch (Exception ex) { ShowStatus(ex.Message, true); }
        ShowDeck(deckState!);
    }
    void WidgetContent(StackPanel body, DeckWidget w, DeviceState state, Border tile)
    {
        void Missing(string text) => body.Children.Add(Ui.Note(text));
        void TileAction(string caption, string detail, Func<Task> action, bool disabled = false)
        {
            body.Children.Add(Ui.Glyph(Ui.KindGlyph(w.Kind), 22, Ui.Accent(w.Accent)));
            if (!string.IsNullOrWhiteSpace(detail)) body.Children.Add(new TextBlock { Text = detail, FontSize = 11, Foreground = Ui.Brush("#A5B5C8"), Margin = new Thickness(0, 2, 0, 0) });
            if (disabled) { body.Children.Add(Ui.Note(caption)); return; }
            if (!deckEditing)
            {
                tile.Cursor = Cursors.Hand;
                tile.MouseLeftButtonUp += async (_, e) =>
                {
                    if (e.Handled || busyWidgets.Contains(w.Id)) return;
                    e.Handled = true;
                    await RunWidget(w.Id, action);
                };
            }
        }
        switch (w.Kind)
        {
            case "output-volume":
            case "input-volume":
                var audio = w.Kind == "input-volume" ? state.Input : state.Audio; bool input = w.Kind == "input-volume";
                if (audio == null || audio.Error != null || !audio.Devices.Any(d => d.IsDefault)) { Missing(audio?.Error ?? "没有可用音频设备"); break; }
                var heading = new DockPanel();
                var mute = new Button { Content = Ui.Glyph(audio.Muted ? "\uE74F" : "\uE767", 14), MinWidth = 32, MinHeight = 28, Padding = new Thickness(4), ToolTip = audio.Muted ? "取消静音" : "静音" };
                DockPanel.SetDock(mute, Dock.Right); heading.Children.Add(mute);
                heading.Children.Add(new TextBlock { Text = audio.Devices.First(d => d.IsDefault).Name, FontSize = 11, Foreground = Ui.Brush("#A5B5C8"), VerticalAlignment = VerticalAlignment.Center });
                body.Children.Add(heading);
                mute.Click += async (_, _) => await RunWidget(w.Id, async () => await client.Send(input ? "audio.input.mute.set" : "audio.mute.set", value: audio.Muted ? 0 : 1));
                body.Children.Add(new BrightnessControl("音量", audio.Volume * 100, v => client.Set(input ? "audio.input.volume.set" : "audio.volume.set", "", v)));
                break;
            case "audio-device":
                var output = state.Audio.Devices.FirstOrDefault(d => d.Id == w.Target); if (output == null) { Missing("输出设备未选择或已离线"); break; }
                TileAction(output.IsDefault ? "当前输出" : "切换到此输出", output.Name, async () => { if (!output.IsDefault) await client.Send("audio.output.set", output.Id); }, output.IsDefault);
                break;
            case "display-brightness":
            case "display-sdr":
                var display = state.Displays.FirstOrDefault(d => d.Id == w.Target); if (display == null) { Missing("显示器未选择或已离线"); break; }
                body.Children.Add(new TextBlock { Text = display.Name, FontSize = 11, Foreground = Ui.Brush("#A5B5C8") });
                if (w.Kind == "display-brightness" && display.BrightnessSupported) body.Children.Add(new BrightnessControl("硬件亮度", 100d * (display.Current - display.Minimum) / Math.Max(1, display.Maximum - display.Minimum), v => client.Set("display.brightness.set", display.Id, v)));
                else if (w.Kind == "display-sdr" && display.Color.Mode == "HDR" && display.Color.SdrPercent is double sdr && display.Color.DevicePath is string target) body.Children.Add(new BrightnessControl("SDR 内容亮度", sdr, v => client.Set("display.sdrWhiteLevel.set", target, v)));
                else Missing(w.Kind == "display-sdr" ? "此屏当前未提供 HDR 下的 SDR 调节。" : "此屏当前无法调整硬件亮度。");
                break;
            case "action":
                var action = state.Actions.FirstOrDefault(a => a.Id == w.Target); if (action == null) { Missing("快捷操作未选择或已删除"); break; }
                TileAction(action.Name, null!, async () => await client.Send("action.run", action.Id));
                break;
            case "scene":
                var scene = state.Scenes.FirstOrDefault(s => s.Id == w.Target); if (scene == null) { Missing("场景未选择或已删除"); break; }
                var progress = new TextBlock { FontSize = 11, Foreground = Ui.Brush("#A5B5C8") };
                TileAction(scene.Name, $"{scene.Steps.Count} 步", async () =>
                {
                    progress.Text = "执行中…";
                    try { var reply = await client.Send("scene.run", scene.Id); progress.Text = reply.Value is double n ? $"已完成 {n:F0} 步" : "已完成"; }
                    catch (Exception ex) { progress.Text = ex.Message; throw; }
                });
                body.Children.Add(progress);
                break;
            case "bluetooth":
                var phone = state.Bluetooth.FirstOrDefault(p => p.Id == w.Target); if (phone == null) { Missing("手机未选择或已离线"); break; }
                bool connected = state.ConnectedBluetoothId == phone.Id;
                TileAction(connected ? "断开音频通道" : "连接音频通道", phone.Name, async () => await client.Send(connected ? "bluetooth.disconnect" : "bluetooth.connect", connected ? null : phone.Id));
                break;
            case "clock":
                var clock = new TextBlock { Text = DateTime.Now.ToString("HH:mm"), FontSize = 32, Margin = new Thickness(0), FontWeight = FontWeights.Light };
                body.Children.Add(clock); deckClocks.Add(clock);
                body.Children.Add(new TextBlock { Text = DateTime.Now.ToString("M月d日 ddd"), FontSize = 11, Foreground = Ui.Brush("#A5B5C8") });
                break;
            case "performance":
                var performance = new TextBlock { Text = "…", FontSize = 20, FontWeight = FontWeights.Light };
                body.Children.Add(performance); deckPerformance.Add(performance); break;
            case "note": body.Children.Add(Ui.Note(w.Text ?? "")); break;
        }
    }
    async Task TickDeck()
    {
        foreach (var label in deckClocks) label.Text = DateTime.Now.ToString("HH:mm");
        if (deckSampling || deckPerformance.Count == 0) return; deckSampling = true;
        try
        {
            var result = await client.Send("metrics.get"); var m = result.Metrics;
            foreach (var label in deckPerformance)
                label.Text = m == null ? "—" : m.Error ?? $"{(m.CpuPercent is double cpu ? cpu.ToString("F0") + "%" : "…")}\n{m.MemoryUsed / 1073741824d:F1} GB";
        }
        catch (Exception ex) { foreach (var label in deckPerformance) label.Text = ex.Message; }
        finally { deckSampling = false; }
    }
    public int ExerciseDeckPreview(string directory)
    {
        if (!preview) throw new InvalidOperationException("仅供模拟测试"); int checks = 0;
        void Check(bool value) { checks++; if (!value) throw new InvalidOperationException("Deck UI check failed: " + checks); }
        void Layout() { var root = (FrameworkElement)Content; root.Measure(new Size(960, 640)); root.Arrange(new Rect(0, 0, 960, 640)); root.UpdateLayout(); }
        deckEditing = true; editBase = deckSession.Profile; ShowDeck(deckState!); Layout();
        var widget = CurrentDeckPage.Widgets[0]; var grid = (Grid)deckViews.First(v => v.Widget.Id == widget.Id).View.Child;
        var drag = grid.Children.OfType<Grid>().First().Children.OfType<Thumb>().First();
        drag.RaiseEvent(new DragStartedEventArgs(0, 0) { RoutedEvent = Thumb.DragStartedEvent });
        drag.RaiseEvent(new DragDeltaEventArgs(0, DeckRow * 2) { RoutedEvent = Thumb.DragDeltaEvent });
        drag.RaiseEvent(new DragCompletedEventArgs(0, DeckRow * 2, false) { RoutedEvent = Thumb.DragCompletedEvent });
        Check(CurrentDeckPage.Widgets.Single(w => w.Id == widget.Id).Y == 2);
        Check(editBase.Pages.Single(p => p.Id == deckPageId).Widgets.Single(w => w.Id == widget.Id).Y == 0);
        Layout(); grid = (Grid)deckViews.First(v => v.Widget.Id == widget.Id).View.Child;
        var resize = grid.Children.OfType<Thumb>().First();
        resize.RaiseEvent(new DragStartedEventArgs(0, 0) { RoutedEvent = Thumb.DragStartedEvent });
        resize.RaiseEvent(new DragDeltaEventArgs(0, DeckRow) { RoutedEvent = Thumb.DragDeltaEvent });
        resize.RaiseEvent(new DragCompletedEventArgs(0, DeckRow, false) { RoutedEvent = Thumb.DragCompletedEvent });
        Check(CurrentDeckPage.Widgets.Single(w => w.Id == widget.Id).Height == 3);
        int notifications = 0; deckSession.Changed += () => notifications++;
        deckSession.Commit(deck, editBase); Check(notifications == 1);
        try { deckSession.Commit(editBase, editBase); throw new InvalidOperationException("Stale edit accepted"); } catch (InvalidOperationException ex) { Check(ex.Message.Contains("另一个窗口")); }
        Layout(); SaveDeckImage(directory, "deck-edit.png");
        deckEditing = false; deck = deckSession.Profile; ShowDeck(deckState!); FlipDeck(-1); Check(CurrentDeckPage.Position == -1); FlipDeck(-1); Check(CurrentDeckPage.Position == -1); FlipDeck(1); Check(deckPageId == deck.HomePageId);
        deckEditing = true; ShowDeck(deckState!); AddDeckPage(1); Check(CurrentDeckPage.Position == 2);
        deck = deckSession.Profile; deckPageId = deck.HomePageId; deckEditing = false; ShowDeck(deckState!); Check(deck.Pages.Count == 3);
        Layout(); SaveDeckImage(directory, "deck-use.png");
        selectedWidgetId = CurrentDeckPage.Widgets[0].Id; deckEditing = true; ShowDeck(deckState!); Layout(); Check(inspector.Visibility == Visibility.Visible);
        return checks;
    }
    void SaveDeckImage(string directory, string name)
    {
        System.IO.Directory.CreateDirectory(directory); var root = (FrameworkElement)Content;
        var bitmap = new System.Windows.Media.Imaging.RenderTargetBitmap((int)root.ActualWidth, (int)root.ActualHeight, 96, 96, PixelFormats.Pbgra32); bitmap.Render(root);
        var encoder = new System.Windows.Media.Imaging.PngBitmapEncoder(); encoder.Frames.Add(System.Windows.Media.Imaging.BitmapFrame.Create(bitmap)); using var stream = System.IO.File.Create(System.IO.Path.Combine(directory, name)); encoder.Save(stream);
    }
    public void BeginEditPreview()
    {
        if (!preview || deckState == null) throw new InvalidOperationException("仅供模拟布局检查");
        editBase = deckSession.Profile; deck = editBase; deckEditing = true; ShowDeck(deckState);
    }
}
