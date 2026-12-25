using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Effects;

namespace DeckHand;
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
    readonly List<(TextBlock Time, TextBlock Date)> deckClocks = [];
    readonly List<PerformanceView> deckPerformance = [];
    bool deckSampling;
    double deckCell = 140;
    const double DeckRow = 96;
    /// <summary>Live CPU / memory meters inside a performance tile.</summary>
    sealed record Meter(TextBlock Value, ColumnDefinition Fill, ColumnDefinition Rest)
    {
        public void Set(double percent, string text)
        {
            percent = Math.Clamp(percent, 0, 100);
            Fill.Width = new GridLength(Math.Max(0.001, percent), GridUnitType.Star);
            Rest.Width = new GridLength(Math.Max(0.001, 100 - percent), GridUnitType.Star);
            Value.Text = text;
        }
    }
    sealed record PerformanceView(Meter Cpu, Meter Memory, TextBlock Error);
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
    /// <summary>Online outputs a cycle tile rotates through, in system order. Target is "id|id|…"; empty means every output.</summary>
    internal static List<AudioItem> CycleSet(AudioSnapshot audio, string? target)
    {
        if (string.IsNullOrEmpty(target)) return audio.Devices.ToList();
        var chosen = target.Split('|', StringSplitOptions.RemoveEmptyEntries).ToHashSet();
        return audio.Devices.Where(d => chosen.Contains(d.Id)).ToList();
    }
    internal static AudioItem NextInCycle(List<AudioItem> ring, AudioItem? current)
    {
        int index = current == null ? -1 : ring.FindIndex(d => d.Id == current.Id);
        return ring[(index + 1) % ring.Count];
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
        Title = "DeckHand · " + CurrentDeckPage.Name;
        RefreshPageStrip(state);
        MarkEditing();
        paletteBar.Visibility = deckEditing ? Visibility.Visible : Visibility.Collapsed;
        if (deckEditing) BuildPalette(); else paletteItems.Children.Clear();
        UpdateInspectorLayout();
        if (deckSession.Error != null) deckRoot.Children.Add(Ui.Notice("主页配置读取失败；原文件已保留，当前展示默认布局。", Theme.Danger));
        if (CurrentDeckPage.Widgets.Count == 0) deckRoot.Children.Add(EmptyPage());
        deckRoot.Children.Add(deckCanvas);
        foreach (var widget in CurrentDeckPage.Widgets) BuildWidget(widget, state);
        ResizeDeck();
        if (deckEditing) FillInspector();
        TickClocks();
        if (!preview && !deckEditing) deckTimer.Start();
    }
    FrameworkElement EmptyPage()
    {
        var panel = new StackPanel { HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 36, 0, 12) };
        var tile = Ui.GlyphTile("\uE710", Theme.Accent, 52); tile.HorizontalAlignment = HorizontalAlignment.Center; panel.Children.Add(tile);
        panel.Children.Add(new TextBlock { Text = deckEditing ? "空白页" : "这一页还是空的", FontSize = 16, FontWeight = FontWeights.SemiBold, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 14, 0, 4) });
        panel.Children.Add(new TextBlock { Text = deckEditing ? "从下方模块库拖入，或点击一种模块。" : "点右上角的编辑按钮，把常用控制放进来。", Foreground = Ui.Brush(Theme.Muted), FontSize = 12, HorizontalAlignment = HorizontalAlignment.Center, TextAlignment = TextAlignment.Center });
        return panel;
    }
    void UpdateInspectorLayout()
    {
        double width = pageScroll?.ActualWidth > 0 ? pageScroll.ActualWidth : ActualWidth;
        bool open = deckEditing && width >= 560;
        inspectorColumn.Width = open ? new GridLength(270) : new GridLength(0);
        inspector.Visibility = open ? Visibility.Visible : Visibility.Collapsed;
        inspectorCard.Visibility = inspector.Visibility;
    }
    void RefreshPageStrip(DeviceState state)
    {
        if (pageStrip == null) return;
        pageStrip.Children.Clear();
        var ordered = deck.Pages.OrderBy(p => p.Position).ToList();
        int index = ordered.FindIndex(p => p.Id == deckPageId);
        var prev = Ui.IconButton("\uE76B", "上一页", () => FlipDeck(-1), 11); prev.IsEnabled = index > 0; prev.Margin = new Thickness(0, 0, 4, 0); pageStrip.Children.Add(prev);
        var tabs = new WrapPanel();
        foreach (var page in ordered)
        {
            bool home = page.Id == deck.HomePageId, active = page.Id == deckPageId;
            var label = new StackPanel { Orientation = Orientation.Horizontal };
            if (home) { var g = Ui.Glyph("\uE80F", 12, active ? Theme.Accent : null, !active); g.Margin = new Thickness(0, 0, 7, 0); label.Children.Add(g); }
            label.Children.Add(new TextBlock { Text = page.Name });
            var b = new Button { Content = label, Style = Ui.Style(active ? "TabButtonActive" : "TabButton"), ToolTip = home ? "启动主页" : null };
            b.Click += (_, _) => { deckPageId = page.Id; selectedWidgetId = null; ShowDeck(state); };
            tabs.Children.Add(b);
        }
        pageStrip.Children.Add(new Border { Child = tabs, Padding = new Thickness(3), CornerRadius = new CornerRadius(12), Background = Ui.Brush(Theme.Input), BorderBrush = Ui.Brush(Theme.Line), BorderThickness = new Thickness(1), VerticalAlignment = VerticalAlignment.Center });
        var next = Ui.IconButton("\uE76C", "下一页", () => FlipDeck(1), 11); next.IsEnabled = index < ordered.Count - 1; next.Margin = new Thickness(4, 0, 12, 0); pageStrip.Children.Add(next);
        if (deckEditing)
        {
            pageStrip.Children.Add(Ui.GlyphButton("\uE710", "页面", () => AddDeckPage(1)));
            pageStrip.Children.Add(Ui.GlyphButton("\uE713", "页面设置", EditDeckPage));
            pageStrip.Children.Add(Ui.GlyphButton("\uE711", "取消", () => { deckEditing = false; selectedWidgetId = null; deck = deckSession.Profile; if (!deck.Pages.Any(p => p.Id == deckPageId)) deckPageId = deck.HomePageId; ShowDeck(state); }, "GhostButton"));
            pageStrip.Children.Add(Ui.GlyphButton("\uE73E", "保存", () =>
            {
                try { deckSession.Commit(deck, editBase); deckEditing = false; selectedWidgetId = null; ShowDeck(state); ShowStatus("布局已保存"); }
                catch (Exception ex) { ShowStatus(ex.Message, true); }
            }, "PrimaryButton"));
        }
        else if (deckPageId != deck.HomePageId) pageStrip.Children.Add(Ui.GlyphButton("\uE80F", "回到主页", () => { deckPageId = deck.HomePageId; ShowDeck(state); }, "GhostButton"));
        foreach (var child in pageStrip.Children.OfType<Button>().Where(b => b.Style != Ui.Style("IconButton"))) { child.Margin = new Thickness(0, 0, 6, 0); child.MinHeight = 32; child.VerticalAlignment = VerticalAlignment.Center; }
    }
    void FlipDeck(int delta)
    {
        if (deckState == null) return;
        var list = deck.Pages.OrderBy(p => p.Position).ToList(); int index = list.FindIndex(p => p.Id == deckPageId), next = Math.Clamp(index + delta, 0, list.Count - 1);
        if (index == next) return; deckPageId = list[next].Id; selectedWidgetId = null; ShowDeck(deckState);
        var movement = new TranslateTransform(); deckCanvas.RenderTransform = movement;
        var ease = new CubicEase { EasingMode = EasingMode.EaseOut };
        movement.BeginAnimation(TranslateTransform.XProperty, new DoubleAnimation(delta * 36, 0, TimeSpan.FromMilliseconds(220)) { EasingFunction = ease });
        deckCanvas.BeginAnimation(OpacityProperty, new DoubleAnimation(0.2, 1, TimeSpan.FromMilliseconds(220)) { EasingFunction = ease });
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
            // Each grid cell shows an empty slot plus a small crosshair at the gutter intersection.
            var drawing = new DrawingGroup();
            using (var context = drawing.Open())
            {
                context.DrawRectangle(Brushes.Transparent, null, new Rect(0, 0, deckCell, DeckRow));
                context.DrawRoundedRectangle(Theme.Tint("#FFFFFF", 0x05), new Pen(Theme.Tint("#FFFFFF", 0x0C), 1) { DashStyle = new DashStyle([4, 4], 0) }, new Rect(0.5, 0.5, Math.Max(1, deckCell - 11), DeckRow - 11), 14, 14);
                var cross = new Pen(Theme.Tint(Theme.Accent, 0x55), 1);
                double cx = deckCell - 5, cy = DeckRow - 5;
                context.DrawLine(cross, new Point(cx - 4, cy), new Point(cx + 4, cy));
                context.DrawLine(cross, new Point(cx, cy - 4), new Point(cx, cy + 4));
            }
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
        string accentColor = Ui.Accent(widget.Accent);
        var restEdge = deckEditing ? (Brush)Theme.Tint(accentColor, selected ? (byte)0xFF : (byte)0x70) : Theme.CardEdge(accentColor);
        var border = new Border
        {
            Child = grid, CornerRadius = new CornerRadius(16), Background = Theme.CardFill(accentColor),
            BorderBrush = restEdge,
            BorderThickness = new Thickness(selected ? 1.5 : 1),
            Padding = new Thickness(14, 10, 14, 10),
            Tag = widget.Id
        };
        if (selected) border.Effect = new DropShadowEffect { Color = Theme.ColorOf(accentColor), BlurRadius = 22, ShadowDepth = 0, Opacity = 0.45 };
        var heading = new StackPanel { Orientation = Orientation.Horizontal, IsHitTestVisible = false, Margin = new Thickness(0, 0, 0, 6) };
        var icon = Ui.Glyph(Ui.KindGlyph(widget.Kind), 12, accentColor); icon.Margin = new Thickness(0, 1, 8, 0);
        heading.Children.Add(icon);
        heading.Children.Add(new TextBlock { Text = widget.Title, FontWeight = FontWeights.SemiBold, FontSize = 12.5, Foreground = Ui.Brush(Theme.Text), Margin = new Thickness(0), TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap, VerticalAlignment = VerticalAlignment.Center });
        if (deckEditing)
        {
            var header = new Grid(); header.ColumnDefinitions.Add(new ColumnDefinition()); header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            var move = new Thumb { Cursor = Cursors.SizeAll, ToolTip = "拖动标题移动模块" };
            var template = new ControlTemplate(typeof(Thumb)); var visual = new FrameworkElementFactory(typeof(Border)); visual.SetValue(Border.BackgroundProperty, Brushes.Transparent); template.VisualTree = visual; move.Template = template;
            header.Children.Add(move); header.Children.Add(heading);
            var edit = Ui.IconButton("\uE712", "编辑模块", null, 12); edit.MinWidth = 26; edit.MinHeight = 24; edit.Margin = new Thickness(2, -4, -6, 0);
            Grid.SetColumn(edit, 1); header.Children.Add(edit);
            edit.Click += (_, _) => { selectedWidgetId = widget.Id; ShowDeck(state); };
            grid.Children.Add(header);
            double dx = 0, dy = 0; move.DragStarted += (_, _) => { dx = 0; dy = 0; border.Opacity = 0.85; Panel.SetZIndex(border, 10); };
            move.DragDelta += (_, e) => { dx += e.HorizontalChange; dy += e.VerticalChange; Canvas.SetLeft(border, widget.X * deckCell + dx); Canvas.SetTop(border, widget.Y * DeckRow + dy); };
            move.DragCompleted += (_, e) => { border.Opacity = 1; if (!e.Canceled) MoveWidget(widget, dx, dy, false); else ResizeDeck(); };
            var resize = new Thumb { Width = 18, Height = 18, HorizontalAlignment = HorizontalAlignment.Right, VerticalAlignment = VerticalAlignment.Bottom, Cursor = Cursors.SizeNWSE, ToolTip = "拖动调整模块大小", Margin = new Thickness(0, 0, -8, -4) };
            var gripTemplate = new ControlTemplate(typeof(Thumb)); var grip = new FrameworkElementFactory(typeof(Border));
            grip.SetValue(Border.BackgroundProperty, Brushes.Transparent); grip.SetValue(Border.WidthProperty, 18d); grip.SetValue(Border.HeightProperty, 18d);
            var corner = new FrameworkElementFactory(typeof(Border));
            corner.SetValue(Border.WidthProperty, 9d); corner.SetValue(Border.HeightProperty, 9d);
            corner.SetValue(Border.BorderBrushProperty, Ui.Brush(accentColor)); corner.SetValue(Border.BorderThicknessProperty, new Thickness(0, 0, 2, 2));
            corner.SetValue(Border.CornerRadiusProperty, new CornerRadius(0, 0, 5, 0));
            corner.SetValue(HorizontalAlignmentProperty, HorizontalAlignment.Right); corner.SetValue(VerticalAlignmentProperty, VerticalAlignment.Bottom);
            grip.AppendChild(corner);
            gripTemplate.VisualTree = grip; resize.Template = gripTemplate;
            Grid.SetRow(resize, 1); Panel.SetZIndex(resize, 2); grid.Children.Add(resize);
            double dw = 0, dh = 0; resize.DragStarted += (_, _) => { dw = 0; dh = 0; };
            resize.DragDelta += (_, e) => { dw += e.HorizontalChange; dh += e.VerticalChange; border.Width = Math.Max(40, widget.Width * deckCell - 10 + dw); border.Height = Math.Max(40, widget.Height * DeckRow - 10 + dh); };
            resize.DragCompleted += (_, e) => { if (!e.Canceled) MoveWidget(widget, dw, dh, true); else ResizeDeck(); };
            border.MouseLeftButtonUp += (_, e) => { if (e.OriginalSource == border || e.OriginalSource == grid) { selectedWidgetId = widget.Id; ShowDeck(state); } };
        }
        else grid.Children.Add(heading);
        var body = new StackPanel();
        if (widget.Kind is "clock" or "performance")
        {
            // Fixed-size readouts scale into the tile instead of scrolling.
            body.VerticalAlignment = VerticalAlignment.Center; body.IsEnabled = !deckEditing;
            Grid.SetRow(body, 1); grid.Children.Add(body);
        }
        else
        {
            var scroll = new ScrollViewer { Content = body, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled, IsEnabled = !deckEditing };
            Grid.SetRow(scroll, 1); grid.Children.Add(scroll);
        }
        WidgetContent(body, widget, state, border, accentColor, restEdge);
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
    void WidgetContent(StackPanel body, DeckWidget w, DeviceState state, Border tile, string accent, Brush restEdge)
    {
        void Missing(string text) => body.Children.Add(Ui.Notice(text));
        bool dense = w.Height == 1;
        TextBlock Secondary(string text) => new() { Text = text, FontSize = 11.5, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(0, 1, 0, 0), TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap };
        void TileAction(string caption, string? detail, Func<Task> action, bool disabled = false, string hint = "\uE768")
        {
            var row = new DockPanel { Margin = new Thickness(0, 2, 0, 0) };
            var glyph = Ui.GlyphTile(Ui.KindGlyph(w.Kind), accent, 36); glyph.Margin = new Thickness(0, 0, 12, 0);
            DockPanel.SetDock(glyph, Dock.Left); row.Children.Add(glyph);
            if (disabled)
            {
                var chip = Theme.Chip("当前", accent, false); chip.Margin = new Thickness(8, 0, 0, 0);
                DockPanel.SetDock(chip, Dock.Right); row.Children.Add(chip);
            }
            else if (!deckEditing)
            {
                var go = Ui.Glyph(hint, 11, Theme.Faint); go.Margin = new Thickness(8, 0, 2, 0);
                DockPanel.SetDock(go, Dock.Right); row.Children.Add(go);
                tile.MouseEnter += (_, _) => { go.Foreground = Ui.Brush(accent); tile.BorderBrush = Theme.Tint(accent, 0xC0); };
                tile.MouseLeave += (_, _) => { go.Foreground = Ui.Brush(Theme.Faint); tile.BorderBrush = restEdge; };
            }
            var text = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            text.Children.Add(new TextBlock { Text = string.IsNullOrWhiteSpace(detail) ? caption : detail, FontSize = 13.5, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0), TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap });
            if (!string.IsNullOrWhiteSpace(detail)) text.Children.Add(Secondary(caption));
            row.Children.Add(text);
            body.Children.Add(row);
            if (disabled || deckEditing) return;
            tile.Cursor = Cursors.Hand;
            tile.PreviewMouseLeftButtonDown += (_, _) => tile.Opacity = 0.8;
            tile.MouseLeave += (_, _) => tile.Opacity = 1;
            tile.MouseLeftButtonUp += async (_, e) =>
            {
                tile.Opacity = 1;
                if (e.Handled || busyWidgets.Contains(w.Id)) return;
                e.Handled = true;
                await RunWidget(w.Id, action);
            };
        }
        switch (w.Kind)
        {
            case "output-volume":
            case "input-volume":
                var audio = w.Kind == "input-volume" ? state.Input : state.Audio; bool input = w.Kind == "input-volume";
                if (audio == null || audio.Error != null || !audio.Devices.Any(d => d.IsDefault)) { Missing(audio?.Error ?? "没有可用音频设备"); break; }
                var heading = new DockPanel();
                string muteGlyph = input ? (audio.Muted ? "\uEC54" :"\uE720") : (audio.Muted ? "\uE74F" : "\uE767");
                var mute = Ui.IconButton(muteGlyph, audio.Muted ? "取消静音" : "静音", null, 14);
                mute.MinWidth = 30; mute.MinHeight = 28; mute.Margin = new Thickness(6, 0, -4, 0);
                if (audio.Muted) { mute.Foreground = Ui.Brush(Theme.Danger); mute.Background = Theme.Tint(Theme.Danger, 0x1C); }
                DockPanel.SetDock(mute, Dock.Right); heading.Children.Add(mute);
                mute.Click += async (_, _) => await RunWidget(w.Id, async () => await client.Send(input ? "audio.input.mute.set" : "audio.mute.set", value: audio.Muted ? 0 : 1));
                var volume = new BrightnessControl(input ? "输入音量" : "音量", audio.Volume * 100, v => client.Set(input ? "audio.input.volume.set" : "audio.volume.set", "", v), accent: accent, dense: dense);
                var deviceLabel = audio.Devices.First(d => d.IsDefault).Name;
                if (dense)
                {
                    // One-row tile: mute button and slider share a single line; device name moves to the tooltip.
                    tile.ToolTip = deviceLabel; heading.Children.Add(volume); body.Children.Add(heading);
                    break;
                }
                if (audio.Muted) { var chip = Theme.Chip("已静音", Theme.Danger, false); DockPanel.SetDock(chip, Dock.Right); heading.Children.Add(chip); }
                var deviceName = Secondary(deviceLabel); deviceName.VerticalAlignment = VerticalAlignment.Center;
                heading.Children.Add(deviceName);
                body.Children.Add(heading);
                body.Children.Add(volume);
                break;
            case "audio-device":
                var output = state.Audio.Devices.FirstOrDefault(d => d.Id == w.Target); if (output == null) { Missing("输出设备未选择或已离线"); break; }
                TileAction(output.IsDefault ? "当前输出" : "点按切换到此输出", output.Name, async () => { if (!output.IsDefault) await client.Send("audio.output.set", output.Id); }, output.IsDefault, "\uE8AB");
                break;
            case "audio-cycle":
                if (state.Audio.Error != null) { Missing(state.Audio.Error); break; }
                var ring = CycleSet(state.Audio, w.Target);
                if (ring.Count < 2) { Missing(ring.Count == 0 ? "循环列表里的设备都已离线" : "循环列表里只有一个在线设备，至少需要两个"); break; }
                var now = ring.FirstOrDefault(d => d.IsDefault);
                var upcoming = NextInCycle(ring, now);
                TileAction($"下一个 → {upcoming.Name}", now?.Name ?? "当前输出不在循环列表中", async () =>
                {
                    // Re-read the latest state so rapid taps advance from what is really active.
                    var latest = client.State?.Devices.Audio ?? state.Audio;
                    var list = CycleSet(latest, w.Target);
                    if (list.Count < 2) return;
                    await client.Send("audio.output.set", NextInCycle(list, list.FirstOrDefault(d => d.IsDefault)).Id);
                }, hint: Ui.KindGlyph("audio-cycle"));
                var dots = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(48, 8, 0, 0) };
                foreach (var d in ring)
                {
                    var pip = new Border { Width = d.IsDefault ? 18 : 6, Height = 6, CornerRadius = new CornerRadius(3), Margin = new Thickness(0, 0, 5, 0), Background = d.IsDefault ? Ui.Brush(accent) : Theme.Tint(Theme.Text, 0x30), ToolTip = d.Name };
                    dots.Children.Add(pip);
                }
                if (!dense) body.Children.Add(dots);
                break;
            case "display-brightness":
            case "display-sdr":
                var display = state.Displays.FirstOrDefault(d => d.Id == w.Target); if (display == null) { Missing("显示器未选择或已离线"); break; }
                var screen = new DockPanel();
                var mode = Theme.Chip(display.Color.Mode == "Unknown" ? "—" : display.Color.Mode, display.Color.Mode == "HDR" ? Theme.Warn : Theme.Muted); mode.Margin = new Thickness(6, 0, 0, 0);
                DockPanel.SetDock(mode, Dock.Right); screen.Children.Add(mode);
                screen.Children.Add(Secondary(display.Name));
                if (dense) tile.ToolTip = $"{display.Name} · {display.Color.Mode}"; else body.Children.Add(screen);
                if (w.Kind == "display-brightness" && display.BrightnessSupported) body.Children.Add(new BrightnessControl("硬件亮度", 100d * (display.Current - display.Minimum) / Math.Max(1, display.Maximum - display.Minimum), v => client.Set("display.brightness.set", display.Id, v), accent: accent, dense: dense));
                else if (w.Kind == "display-sdr" && display.Color.Mode == "HDR" && display.Color.SdrPercent is double sdr && display.Color.DevicePath is string target) body.Children.Add(new BrightnessControl("SDR 内容亮度", sdr, v => client.Set("display.sdrWhiteLevel.set", target, v), accent: accent, dense: dense));
                else Missing(w.Kind == "display-sdr" ? "此屏当前未提供 HDR 下的 SDR 调节。" : "此屏当前无法调整硬件亮度。");
                break;
            case "action":
                var action = state.Actions.FirstOrDefault(a => a.Id == w.Target); if (action == null) { Missing("快捷操作未选择或已删除"); break; }
                TileAction(action.Shortcut ?? "点按运行", action.Name, async () => await client.Send("action.run", action.Id));
                break;
            case "scene":
                var scene = state.Scenes.FirstOrDefault(s => s.Id == w.Target); if (scene == null) { Missing("场景未选择或已删除"); break; }
                var progress = new TextBlock { FontSize = 11, Foreground = Ui.Brush(accent), Margin = new Thickness(48, 2, 0, 0) };
                TileAction($"{scene.Steps.Count} 个步骤 · 点按执行", scene.Name, async () =>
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
                TileAction(connected ? "已连接 · 点按断开" : "点按连接音频通道", phone.Name, async () => await client.Send(connected ? "bluetooth.disconnect" : "bluetooth.connect", connected ? null : phone.Id), hint: connected ? "\uE711" : "\uE71B");
                break;
            case "clock":
                var time = new TextBlock { FontFamily = Theme.Numeric, FontSize = 40, FontWeight = FontWeights.Light, Margin = new Thickness(0, -4, 0, -4), TextWrapping = TextWrapping.NoWrap, VerticalAlignment = VerticalAlignment.Center };
                var date = new TextBlock { FontFamily = Theme.Mono, FontSize = 11, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(14, 0, 0, 0), TextWrapping = TextWrapping.NoWrap, VerticalAlignment = VerticalAlignment.Center, LineHeight = 16 };
                body.Children.Add(new Viewbox { Stretch = Stretch.Uniform, StretchDirection = StretchDirection.DownOnly, HorizontalAlignment = HorizontalAlignment.Left, Child = new StackPanel { Orientation = Orientation.Horizontal, Children = { time, date } } });
                deckClocks.Add((time, date));
                break;
            case "performance":
                Meter Row(string label, string color)
                {
                    var row = new Grid { Margin = new Thickness(0, 3, 0, 3) };
                    row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(34) });
                    row.ColumnDefinitions.Add(new ColumnDefinition());
                    row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(62) });
                    row.Children.Add(new TextBlock { Text = label, FontFamily = Theme.Mono, FontSize = 10.5, Foreground = Ui.Brush(Theme.Muted), Margin = new Thickness(0), VerticalAlignment = VerticalAlignment.Center });
                    var bar = new Grid { Height = 5, VerticalAlignment = VerticalAlignment.Center, ClipToBounds = true };
                    var fill = new ColumnDefinition { Width = new GridLength(0.001, GridUnitType.Star) }; var rest = new ColumnDefinition { Width = new GridLength(100, GridUnitType.Star) };
                    bar.ColumnDefinitions.Add(fill); bar.ColumnDefinitions.Add(rest);
                    var track = new Border { CornerRadius = new CornerRadius(3), Background = Ui.Brush("#1E2738") }; Grid.SetColumnSpan(track, 2); bar.Children.Add(track);
                    bar.Children.Add(new Border { CornerRadius = new CornerRadius(3), Background = Theme.Gradient(color, Theme.PairOf(color), 0) });
                    Grid.SetColumn(bar, 1); row.Children.Add(bar);
                    var value = new TextBlock { Text = "…", FontFamily = Theme.Numeric, FontSize = 13, Margin = new Thickness(0), TextAlignment = TextAlignment.Right, VerticalAlignment = VerticalAlignment.Center, TextWrapping = TextWrapping.NoWrap };
                    Grid.SetColumn(value, 2); row.Children.Add(value);
                    body.Children.Add(row);
                    return new Meter(value, fill, rest);
                }
                var cpuMeter = Row("CPU", accent); var memoryMeter = Row("MEM", Theme.PairOf(accent));
                var error = new TextBlock { FontSize = 11, Foreground = Ui.Brush(Theme.Danger), Margin = new Thickness(0), Visibility = Visibility.Collapsed, TextTrimming = TextTrimming.CharacterEllipsis };
                body.Children.Add(error);
                deckPerformance.Add(new PerformanceView(cpuMeter, memoryMeter, error));
                break;
            case "note":
                body.Children.Add(new TextBlock { Text = w.Text ?? "", Foreground = Ui.Brush(Theme.Muted), FontSize = 12.5, Margin = new Thickness(0), LineHeight = 18 });
                break;
        }
    }
    void TickClocks()
    {
        var now = DateTime.Now;
        var chinese = System.Globalization.CultureInfo.GetCultureInfo("zh-CN");
        foreach (var (time, date) in deckClocks) { time.Text = now.ToString("HH:mm"); date.Text = now.ToString("dddd", chinese) + "\n" + now.ToString("M月d日"); }
    }
    async Task TickDeck()
    {
        TickClocks();
        if (deckSampling || deckPerformance.Count == 0) return; deckSampling = true;
        try
        {
            var result = await client.Send("metrics.get"); var m = result.Metrics;
            foreach (var view in deckPerformance)
            {
                view.Error.Text = m == null ? "采样不可用" : m.Error ?? "";
                view.Error.Visibility = string.IsNullOrEmpty(view.Error.Text) ? Visibility.Collapsed : Visibility.Visible;
                if (m == null || m.Error != null) continue;
                if (m.CpuPercent is double cpu) view.Cpu.Set(cpu, $"{cpu:F0}%"); else view.Cpu.Value.Text = "…";
                double used = m.MemoryUsed / 1073741824d;
                view.Memory.Set(m.MemoryTotal > 0 ? 100d * m.MemoryUsed / m.MemoryTotal : 0, $"{used:F1}G");
            }
        }
        catch (Exception ex) { foreach (var view in deckPerformance) { view.Error.Text = ex.Message; view.Error.Visibility = Visibility.Visible; } }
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
        // Cycle tile: wrap-around order, subset filtering, and that the tile renders.
        var a = new AudioItem("a", "A", false); var b = new AudioItem("b", "B", true); var c = new AudioItem("c", "C", false);
        var all = new AudioSnapshot([a, b, c], 0.5f, false, null);
        Check(NextInCycle(CycleSet(all, null), b).Id == "c" && NextInCycle(CycleSet(all, null), c).Id == "a" && NextInCycle(CycleSet(all, "a|c"), null).Id == "a");
        Check(CycleSet(all, "c|a|gone").Select(d => d.Id).SequenceEqual(["a", "c"]));
        _ = AddWidgetOfKind("audio-cycle");
        var cycleTile = CurrentDeckPage.Widgets.FirstOrDefault(w => w.Kind == "audio-cycle"); Check(cycleTile != null && cycleTile.Target == null);
        deckEditing = false; ShowDeck(deckState!); Layout(); Check(deckViews.Any(v => v.Widget.Kind == "audio-cycle")); SaveDeckImage(directory, "deck-cycle.png");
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
