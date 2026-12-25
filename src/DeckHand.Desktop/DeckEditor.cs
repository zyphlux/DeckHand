using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Shapes;

namespace DeckHand;
public partial class MainWindow
{
    record Choice(string Id, string Name) { public override string ToString() => Name; }
    Window Dialog(string title, out StackPanel panel)
    {
        var window = new Window { Title = title, Width = 420, Height = 520, MinWidth = 360, MinHeight = 320, Background = Ui.Brush(Theme.Canvas), Foreground = Ui.Brush(Theme.Text), FontFamily = Theme.UiFont, FontSize = 13, WindowStartupLocation = WindowStartupLocation.CenterOwner, ResizeMode = ResizeMode.CanResize };
        if (IsVisible) window.Owner = this;
        Theme.ApplyChrome(window, Theme.Canvas);
        panel = new StackPanel { Margin = new Thickness(24, 20, 24, 20) };
        panel.Children.Add(Theme.Overline("SETTINGS"));
        panel.Children.Add(new TextBlock { Text = title, FontSize = 20, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 6) });
        var root = new Grid(); root.Children.Add(Theme.Backdrop());
        root.Children.Add(new ScrollViewer { Content = panel, VerticalScrollBarVisibility = ScrollBarVisibility.Auto });
        window.Content = root; return window;
    }
    void BuildPalette()
    {
        paletteItems.Children.Clear();
        var label = new StackPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 16, 0) };
        label.Children.Add(Theme.Overline("MODULES"));
        label.Children.Add(new TextBlock { Text = "拖入画布或点击添加", Foreground = Ui.Brush(Theme.Muted), FontSize = 11, Margin = new Thickness(0), TextWrapping = TextWrapping.NoWrap });
        paletteItems.Children.Add(label);
        foreach (var kind in DeckStore.Kinds)
        {
            var chip = new Border
            {
                Background = Ui.Brush(Theme.SurfaceHigh), BorderBrush = Ui.Brush(Theme.Line), BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(10), Padding = new Thickness(10, 7, 12, 7),
                Margin = new Thickness(0, 2, 8, 6), Cursor = Cursors.Hand, Tag = kind, ToolTip = "点击添加，或拖到网格中的位置",
                Child = new StackPanel
                {
                    Orientation = Orientation.Horizontal,
                    Children = { Ui.Glyph(Ui.KindGlyph(kind), 14, Theme.Accent), new TextBlock { Text = Ui.KindName(kind), Margin = new Thickness(8, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center, TextWrapping = TextWrapping.NoWrap } }
                }
            };
            chip.MouseEnter += (_, _) => { chip.BorderBrush = Theme.Tint(Theme.Accent, 0xA0); chip.Background = Ui.Brush(Theme.Hover); };
            chip.MouseLeave += (_, _) => { chip.BorderBrush = Ui.Brush(Theme.Line); chip.Background = Ui.Brush(Theme.SurfaceHigh); };
            Point origin = default; bool pressed = false;
            chip.PreviewMouseLeftButtonDown += (_, e) => { pressed = true; origin = e.GetPosition(chip); };
            chip.PreviewMouseMove += (_, e) =>
            {
                if (!pressed || e.LeftButton != MouseButtonState.Pressed) return;
                var delta = e.GetPosition(chip) - origin;
                if (Math.Abs(delta.X) + Math.Abs(delta.Y) < 8) return;
                pressed = false;
                DragDrop.DoDragDrop(chip, new DataObject(DataFormats.StringFormat, kind), DragDropEffects.Copy);
            };
            chip.PreviewMouseLeftButtonUp += (_, _) =>
            {
                if (!pressed) return;
                pressed = false;
                _ = AddWidgetOfKind(kind);
            };
            paletteItems.Children.Add(chip);
        }
    }
    async Task AddWidgetOfKind(string kind, int? column = null, int? row = null)
    {
        if (deckState == null) return;
        var (width, height) = DeckStore.DefaultSize(kind);
        width = Math.Min(width, PageColumns);
        string? target = null; string title = Ui.KindName(kind); string? text = null;
        if (kind is "audio-device")
        {
            var device = deckState.Audio.Devices.FirstOrDefault(d => !d.IsDefault) ?? deckState.Audio.Devices.FirstOrDefault();
            if (device == null) { ShowStatus("没有可切换的音频输出。", true); return; }
            target = device.Id; title = device.Name;
        }
        else if (kind is "display-brightness" or "display-sdr")
        {
            var display = deckState.Displays.FirstOrDefault();
            if (display == null) { ShowStatus("没有可用的显示器。", true); return; }
            target = display.Id; title = display.Name;
        }
        else if (kind == "action")
        {
            if (deckState.Actions.Count == 0)
            {
                var created = await PromptSaveAction();
                if (created == null) return;
                target = created.Id; title = created.Name;
            }
            else { target = deckState.Actions[0].Id; title = deckState.Actions[0].Name; }
        }
        else if (kind == "scene")
        {
            if (deckState.Scenes.Count == 0)
            {
                var created = await PromptSaveScene();
                if (created == null) return;
                target = created.Id; title = created.Name;
            }
            else { target = deckState.Scenes[0].Id; title = deckState.Scenes[0].Name; }
        }
        else if (kind == "bluetooth")
        {
            var phone = deckState.Bluetooth.FirstOrDefault();
            if (phone == null) { ShowStatus("没有已配对的手机。请先在 Windows 中配对。", true); return; }
            target = phone.Id; title = phone.Name;
        }
        else if (kind == "note") text = "";
        int columns = PageColumns;
        if (column is int cx && row is int cy && cx >= 0 && cy >= 0 && cx + width <= columns && cy + height <= 24)
        {
            var candidate = new DeckWidget(Guid.NewGuid().ToString(), kind, title, cx, cy, width, height, target, text);
            try { deck = DeckStore.UpdateWidget(deck, deckPageId, candidate); selectedWidgetId = candidate.Id; ShowDeck(deckState); return; }
            catch (InvalidDataException) { }
        }
        var free = DeckStore.FindSpace(CurrentDeckPage, columns, width, height) ?? throw ShowFail("没有足够空位，请缩小模块或新建一页。");
        var widget = new DeckWidget(Guid.NewGuid().ToString(), kind, title, free.X, free.Y, width, height, target, text);
        try { deck = DeckStore.UpdateWidget(deck, deckPageId, widget); selectedWidgetId = widget.Id; ShowDeck(deckState); }
        catch (Exception ex) { ShowStatus(ex.Message, true); }
    }
    static HashSet<string>? CycleIds(string? target) => string.IsNullOrEmpty(target) ? null : target.Split('|', StringSplitOptions.RemoveEmptyEntries).ToHashSet();
    Exception ShowFail(string message) { ShowStatus(message, true); return new InvalidOperationException(message); }
    async Task<SavedAction?> PromptSaveAction()
    {
        var picker = new Microsoft.Win32.OpenFileDialog();
        if (picker.ShowDialog(this) != true) return null;
        var action = new SavedAction(Guid.NewGuid().ToString(), System.IO.Path.GetFileNameWithoutExtension(picker.FileName), picker.FileName);
        try { await client.Send("action.save", action: action); if (client.State != null) deckState = client.State.Devices; return action; }
        catch (Exception ex) { ShowStatus(ex.Message, true); return null; }
    }
    async Task<SavedScene?> PromptSaveScene()
    {
        if (deckState == null) return null;
        var scene = BuildSceneFromState("场景", deckState, []);
        try { await client.Send("scene.save", scene: scene); if (client.State != null) deckState = client.State.Devices; return scene; }
        catch (Exception ex) { ShowStatus(ex.Message, true); return null; }
    }
    static SavedScene BuildSceneFromState(string name, DeviceState state, IEnumerable<SavedAction> extra)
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
        return new(Guid.NewGuid().ToString(), name, steps);
    }
    void FillInspector()
    {
        inspector.Children.Clear();
        inspector.Children.Add(Theme.Overline("INSPECTOR"));
        inspector.Children.Add(new TextBlock { Text = "模块设置", FontWeight = FontWeights.SemiBold, FontSize = 16, Margin = new Thickness(0, 0, 0, 4) });
        var widget = CurrentDeckPage.Widgets.FirstOrDefault(w => w.Id == selectedWidgetId);
        if (widget == null) { inspector.Children.Add(Ui.Note("点选一个模块，或从下方模块库拖入新模块。")); return; }
        var title = Ui.Field(inspector, "显示名称", widget.Title);
        inspector.Children.Add(Ui.Label("模块内容"));
        var kind = new ComboBox { ItemsSource = DeckStore.Kinds.Select(Ui.KindName).ToArray(), SelectedIndex = Math.Max(0, Array.IndexOf(DeckStore.Kinds, widget.Kind)), Margin = new Thickness(0, 0, 0, 6) };
        inspector.Children.Add(kind);
        inspector.Children.Add(Ui.Label("绑定设备 / 操作"));
        var target = new ComboBox { Margin = new Thickness(0, 0, 0, 6) };
        inspector.Children.Add(target);
        // Cycle tiles bind to a set of outputs rather than one target.
        var cyclePanel = new StackPanel { Margin = new Thickness(0, 0, 0, 6) };
        var cycleBoxes = new List<(string Id, CheckBox Box)>();
        inspector.Children.Add(cyclePanel);
        void Targets()
        {
            if (deckState == null) return;
            var type = DeckStore.Kinds[kind.SelectedIndex];
            bool cycle = type == "audio-cycle";
            target.Visibility = cycle ? Visibility.Collapsed : Visibility.Visible;
            cyclePanel.Children.Clear(); cycleBoxes.Clear();
            if (cycle)
            {
                var savedSet = widget.Kind == type ? widget.Target : null;
                var picked = CycleIds(savedSet);
                foreach (var device in deckState.Audio.Devices)
                {
                    var box = new CheckBox { Content = device.Name, IsChecked = picked == null || picked.Contains(device.Id), Margin = new Thickness(0, 3, 0, 3), ToolTip = device.Name };
                    cycleBoxes.Add((device.Id, box)); cyclePanel.Children.Add(box);
                }
                cyclePanel.Children.Add(Ui.Note("点按一次切到列表里的下一个输出，到末尾后回到第一个。全选时新接入的设备也会自动加入。"));
                return;
            }
            List<Choice> choices = type switch
            {
                "audio-device" => deckState.Audio.Devices.Select(d => new Choice(d.Id, d.Name)).ToList(),
                "display-brightness" or "display-sdr" => deckState.Displays.Select(d => new Choice(d.Id, d.Name)).ToList(),
                "action" => deckState.Actions.Select(a => new Choice(a.Id, a.Name)).ToList(),
                "scene" => deckState.Scenes.Select(s => new Choice(s.Id, s.Name)).ToList(),
                "bluetooth" => deckState.Bluetooth.Select(p => new Choice(p.Id, p.Name)).ToList(),
                _ => []
            };
            bool requires = type is "audio-device" or "display-brightness" or "display-sdr" or "action" or "scene" or "bluetooth";
            choices.Insert(0, new("", requires ? "请选择内容" : "无需绑定（音频跟随系统默认设备）"));
            if (widget.Kind == type && widget.Target is string saved && saved.Length > 0 && choices.All(c => c.Id != saved)) choices.Add(new(saved, "已离线 / 已删除的原目标"));
            target.ItemsSource = choices; target.SelectedItem = choices.FirstOrDefault(c => widget.Kind == type && c.Id == widget.Target) ?? choices[0]; target.IsEnabled = requires;
        }
        kind.SelectionChanged += (_, _) => Targets(); Targets();
        var text = Ui.Field(inspector, "文字内容", widget.Text ?? ""); text.AcceptsReturn = true; text.Height = 64; text.TextWrapping = TextWrapping.Wrap; text.VerticalContentAlignment = VerticalAlignment.Top;

        // Accent: four swatches instead of a dropdown of colour names.
        inspector.Children.Add(Ui.Label("强调色"));
        string accent = widget.Accent;
        var swatches = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 6) };
        var rings = new List<(string Name, Ellipse Ring)>();
        foreach (var (name, label) in new[] { ("mint", "薄荷"), ("blue", "天蓝"), ("violet", "紫罗兰"), ("amber", "琥珀") })
        {
            var color = Ui.Accent(name);
            var ring = new Ellipse { Width = 30, Height = 30, StrokeThickness = 2, Stroke = name == accent ? Ui.Brush(Theme.Text) : System.Windows.Media.Brushes.Transparent };
            var swatch = new Grid { Width = 30, Height = 30, Margin = new Thickness(0, 0, 10, 0), Cursor = Cursors.Hand, ToolTip = label, Background = System.Windows.Media.Brushes.Transparent };
            swatch.Children.Add(ring);
            swatch.Children.Add(new Ellipse { Width = 20, Height = 20, Fill = Theme.Gradient(color, Theme.PairOf(color)) });
            swatch.MouseLeftButtonUp += (_, _) => { accent = name; foreach (var (n, r) in rings) r.Stroke = n == name ? Ui.Brush(Theme.Text) : System.Windows.Media.Brushes.Transparent; };
            rings.Add((name, ring)); swatches.Children.Add(swatch);
        }
        inspector.Children.Add(swatches);

        inspector.Children.Add(Ui.Label($"尺寸 · {widget.Width} × {widget.Height} 格"));
        var size = new UniformGrid { Columns = 4, Margin = new Thickness(0, 0, 0, 6) };
        Button SizeButton(string glyph, string tip, int dw, int dh)
        {
            var b = Ui.IconButton(glyph, tip, () => ApplySize(widget, dw, dh), 12);
            b.Style = Ui.Style("IconButton"); b.Background = Ui.Brush(Theme.Input); b.BorderBrush = Ui.Brush(Theme.Line); b.Margin = new Thickness(0, 0, 6, 0);
            return b;
        }
        size.Children.Add(SizeButton("\uE76B", "宽度 −", -1, 0));
        size.Children.Add(SizeButton("\uE76C", "宽度 ＋", 1, 0));
        size.Children.Add(SizeButton("\uE70E", "高度 −", 0, -1));
        size.Children.Add(SizeButton("\uE70D", "高度 ＋", 0, 1));
        inspector.Children.Add(size);
        var advanced = new Expander { Header = "高级：坐标" };
        var advancedBody = new StackPanel();
        var x = Ui.Field(advancedBody, "列位置", widget.X.ToString());
        var y = Ui.Field(advancedBody, "行位置", widget.Y.ToString());
        advanced.Content = advancedBody; inspector.Children.Add(advanced);
        var error = new TextBlock { Foreground = Ui.Brush(Theme.Danger), FontSize = 12 }; inspector.Children.Add(error);
        var apply = Ui.GlyphButton("\uE73E", "应用到草稿", () =>
        {
            try
            {
                int col = int.Parse(x.Text), row = int.Parse(y.Text);
                var selected = (Choice?)target.SelectedItem;
                var newKind = DeckStore.Kinds[kind.SelectedIndex];
                string? bound = string.IsNullOrEmpty(selected?.Id) ? null : selected.Id;
                if (newKind == "audio-cycle")
                {
                    var on = cycleBoxes.Where(c => c.Box.IsChecked == true).Select(c => c.Id).ToList();
                    if (on.Count < 2) { error.Text = "循环切换至少要选两个输出设备。"; return; }
                    // Everything ticked is stored as "all" so devices plugged in later join the cycle too.
                    bound = on.Count == cycleBoxes.Count ? null : string.Join("|", on);
                }
                var next = widget with
                {
                    Kind = newKind,
                    Title = title.Text.Trim(),
                    X = col, Y = row,
                    Target = bound,
                    Text = text.Text,
                    Accent = accent
                };
                deck = DeckStore.UpdateWidget(deck, deckPageId, next); selectedWidgetId = next.Id; ShowDeck(deckState!);
            }
            catch (Exception ex) { error.Text = ex is FormatException or OverflowException ? "坐标请输入整数。" : ex.Message; }
        }, "PrimaryButton");
        apply.HorizontalAlignment = HorizontalAlignment.Stretch; apply.Margin = new Thickness(0, 6, 0, 4);
        inspector.Children.Add(apply);
        var remove = Ui.GlyphButton("\uE74D", "移除模块", () =>
        {
            try { deck = DeckStore.RemoveWidget(deck, deckPageId, widget.Id); selectedWidgetId = null; ShowDeck(deckState!); }
            catch (Exception ex) { error.Text = ex.Message; }
        }, "DangerButton");
        remove.HorizontalAlignment = HorizontalAlignment.Stretch; remove.Margin = new Thickness(0, 4, 0, 0);
        inspector.Children.Add(remove);
    }
    void ApplySize(DeckWidget widget, int dw, int dh)
    {
        try
        {
            var next = widget with { Width = Math.Clamp(widget.Width + dw, 1, PageColumns - widget.X), Height = Math.Clamp(widget.Height + dh, 1, Math.Min(6, 24 - widget.Y)) };
            deck = DeckStore.UpdateWidget(deck, deckPageId, next); selectedWidgetId = next.Id; ShowDeck(deckState!);
        }
        catch (Exception ex) { ShowStatus(ex.Message, true); }
    }
    void AddDeckPage(int direction)
    {
        try
        {
            int position = direction < 0 ? deck.Pages.Min(p => p.Position) - 1 : deck.Pages.Max(p => p.Position) + 1;
            var page = new DeckPage(Guid.NewGuid().ToString(), "新页面", position, []);
            var next = deck with { Pages = [.. deck.Pages, page] }; DeckStore.Validate(next); deck = next; deckPageId = page.Id; selectedWidgetId = null; ShowDeck(deckState!);
        }
        catch (Exception ex) { ShowStatus(ex.Message, true); }
    }
    void EditDeckPage()
    {
        var page = CurrentDeckPage; var dialog = Dialog("页面设置", out var panel); dialog.Height = 540;
        var name = Ui.Field(panel, "页面名称", page.Name);
        var columns = Ui.Field(panel, "本页网格列数：2–6（空白则用默认）", (page.Columns ?? PageColumns).ToString());
        panel.Children.Add(Ui.Note("修改列数只影响这一页。若模块超出边界，请先缩小或移动模块。"));
        var advanced = new Expander { Header = "高级：排序编号" };
        var advancedBody = new StackPanel();
        var position = Ui.Field(advancedBody, "位置编号（从小到大、从左到右）", page.Position.ToString());
        advanced.Content = advancedBody; panel.Children.Add(advanced);
        var home = new CheckBox { Content = "设为启动主页", IsChecked = page.Id == deck.HomePageId, Margin = new Thickness(0, 14, 0, 8) }; panel.Children.Add(home);
        var error = new TextBlock { Foreground = Ui.Brush(Theme.Danger) }; panel.Children.Add(error);
        var buttons = new WrapPanel(); panel.Children.Add(buttons);
        buttons.Children.Add(Ui.GlyphButton("\uE73E", "应用到草稿", () =>
        {
            try
            {
                int cols = int.Parse(columns.Text);
                var next = deck with
                {
                    HomePageId = home.IsChecked == true ? page.Id : deck.HomePageId,
                    Pages = deck.Pages.Select(p => p.Id == page.Id ? p with { Name = name.Text.Trim(), Position = int.Parse(position.Text), Columns = cols } : p).ToList()
                };
                DeckStore.Validate(next); deck = next; dialog.Close(); ShowDeck(deckState!);
            }
            catch (Exception ex) { error.Text = ex is FormatException or OverflowException ? "列数和编号请输入整数。" : ex.Message; }
        }, "PrimaryButton"));
        if (deck.Pages.Count > 1) buttons.Children.Add(Ui.GlyphButton("\uE74D", "移除此页", () =>
        {
            var remaining = deck.Pages.Where(p => p.Id != page.Id).OrderBy(p => p.Position).ToList();
            deck = deck with { Pages = remaining, HomePageId = deck.HomePageId == page.Id ? remaining[0].Id : deck.HomePageId };
            deckPageId = remaining.Any(p => p.Id == deckPageId) ? deckPageId : deck.HomePageId;
            dialog.Close(); ShowDeck(deckState!);
        }, "DangerButton"));
        panel.Children.Add(Ui.Note("以上修改仅作用于草稿，点击「保存」才会写入。"));
        dialog.ShowDialog();
    }
}
