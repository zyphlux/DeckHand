using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace DeskControl;
public partial class MainWindow
{
    record Choice(string Id, string Name) { public override string ToString() => Name; }
    Window Dialog(string title, out StackPanel panel)
    {
        var window = new Window { Title = title, Width = 420, Height = 520, MinWidth = 360, MinHeight = 320, Background = Ui.Brush("#10151D"), Foreground = Ui.Brush("#EDF3FA"), FontSize = 13, WindowStartupLocation = WindowStartupLocation.CenterOwner, ResizeMode = ResizeMode.CanResize };
        if (IsVisible) window.Owner = this;
        panel = new StackPanel { Margin = new Thickness(20) }; window.Content = new ScrollViewer { Content = panel, VerticalScrollBarVisibility = ScrollBarVisibility.Auto }; return window;
    }
    void BuildPalette()
    {
        paletteItems.Children.Clear();
        paletteItems.Children.Add(new TextBlock { Text = "拖到画布或点击添加", Foreground = Ui.Brush("#A5B5C8"), VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 8, 12, 8) });
        foreach (var kind in DeckStore.Kinds)
        {
            var chip = new Border
            {
                Background = Ui.Brush("#273344"), CornerRadius = new CornerRadius(8), Padding = new Thickness(10, 6, 10, 6),
                Margin = new Thickness(0, 4, 8, 4), Cursor = Cursors.Hand, Tag = kind,
                Child = new StackPanel
                {
                    Orientation = Orientation.Horizontal,
                    Children = { Ui.Glyph(Ui.KindGlyph(kind), 14, "#79E2C5"), new TextBlock { Text = Ui.KindName(kind), Margin = new Thickness(8, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center } }
                }
            };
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
        inspector.Children.Add(new TextBlock { Text = "检查器", FontWeight = FontWeights.SemiBold, FontSize = 15, Margin = new Thickness(0, 0, 0, 10) });
        var widget = CurrentDeckPage.Widgets.FirstOrDefault(w => w.Id == selectedWidgetId);
        if (widget == null) { inspector.Children.Add(Ui.Note("点选一个模块，或从下方拖入新模块。")); return; }
        var title = Ui.Field(inspector, "显示名称", widget.Title);
        Ui.Text(inspector, "模块内容");
        var kind = new ComboBox { ItemsSource = DeckStore.Kinds.Select(Ui.KindName).ToArray(), SelectedIndex = Math.Max(0, Array.IndexOf(DeckStore.Kinds, widget.Kind)), Margin = new Thickness(0, 0, 0, 10) };
        inspector.Children.Add(kind);
        Ui.Text(inspector, "绑定设备 / 操作");
        var target = new ComboBox { Margin = new Thickness(0, 0, 0, 10) };
        inspector.Children.Add(target);
        void Targets()
        {
            if (deckState == null) return;
            var type = DeckStore.Kinds[kind.SelectedIndex];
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
        var text = Ui.Field(inspector, "文字内容", widget.Text ?? ""); text.AcceptsReturn = true; text.Height = 64; text.TextWrapping = TextWrapping.Wrap;
        Ui.Text(inspector, "强调色");
        var accent = new ComboBox { ItemsSource = new[] { "mint", "blue", "violet", "amber" }, SelectedItem = widget.Accent, Margin = new Thickness(0, 0, 0, 10) };
        inspector.Children.Add(accent);
        var size = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 10) };
        Ui.Add(size, "宽度 −", () => ApplySize(widget, -1, 0));
        Ui.Add(size, "宽度 ＋", () => ApplySize(widget, 1, 0));
        Ui.Add(size, "高度 −", () => ApplySize(widget, 0, -1));
        Ui.Add(size, "高度 ＋", () => ApplySize(widget, 0, 1));
        inspector.Children.Add(size);
        inspector.Children.Add(new TextBlock { Text = $"{widget.Width} × {widget.Height} 格", Foreground = Ui.Brush("#A5B5C8"), Margin = new Thickness(0, 0, 0, 8) });
        var advanced = new Expander { Header = "高级：坐标", Foreground = Ui.Brush("#EDF3FA") };
        var advancedBody = new StackPanel();
        var x = Ui.Field(advancedBody, "列位置", widget.X.ToString());
        var y = Ui.Field(advancedBody, "行位置", widget.Y.ToString());
        advanced.Content = advancedBody; inspector.Children.Add(advanced);
        var error = new TextBlock { Foreground = Ui.Brush("#FFACAC") }; inspector.Children.Add(error);
        var apply = Ui.Add(inspector, "应用到草稿", () =>
        {
            try
            {
                int col = int.Parse(x.Text), row = int.Parse(y.Text);
                var selected = (Choice?)target.SelectedItem;
                var next = widget with
                {
                    Kind = DeckStore.Kinds[kind.SelectedIndex],
                    Title = title.Text.Trim(),
                    X = col, Y = row,
                    Target = string.IsNullOrEmpty(selected?.Id) ? null : selected.Id,
                    Text = text.Text,
                    Accent = accent.SelectedItem?.ToString() ?? "mint"
                };
                deck = DeckStore.UpdateWidget(deck, deckPageId, next); selectedWidgetId = next.Id; ShowDeck(deckState!);
            }
            catch (Exception ex) { error.Text = ex is FormatException or OverflowException ? "坐标请输入整数。" : ex.Message; }
        });
        apply.Style = (Style)FindResource("PrimaryButton");
        Ui.Add(inspector, "移除模块", () =>
        {
            try { deck = DeckStore.RemoveWidget(deck, deckPageId, widget.Id); selectedWidgetId = null; ShowDeck(deckState!); }
            catch (Exception ex) { error.Text = ex.Message; }
        });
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
        var page = CurrentDeckPage; var dialog = Dialog("页面设置", out var panel); dialog.Height = 480;
        var name = Ui.Field(panel, "页面名称", page.Name);
        var columns = Ui.Field(panel, "本页网格列数：2–6（空白则用默认）", (page.Columns ?? PageColumns).ToString());
        panel.Children.Add(Ui.Note("修改列数只影响这一页。若模块超出边界，请先缩小或移动模块。"));
        var advanced = new Expander { Header = "高级：排序编号", Foreground = Ui.Brush("#EDF3FA") };
        var advancedBody = new StackPanel();
        var position = Ui.Field(advancedBody, "位置编号（从小到大、从左到右）", page.Position.ToString());
        advanced.Content = advancedBody; panel.Children.Add(advanced);
        var home = new CheckBox { Content = "设为启动主页", IsChecked = page.Id == deck.HomePageId }; panel.Children.Add(home);
        var error = new TextBlock { Foreground = Ui.Brush("#FFACAC") }; panel.Children.Add(error);
        var buttons = new WrapPanel(); panel.Children.Add(buttons);
        Ui.Add(buttons, "应用到草稿", () =>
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
        });
        if (deck.Pages.Count > 1) Ui.Add(buttons, "移除此页", () =>
        {
            var remaining = deck.Pages.Where(p => p.Id != page.Id).OrderBy(p => p.Position).ToList();
            deck = deck with { Pages = remaining, HomePageId = deck.HomePageId == page.Id ? remaining[0].Id : deck.HomePageId };
            deckPageId = remaining.Any(p => p.Id == deckPageId) ? deckPageId : deck.HomePageId;
            dialog.Close(); ShowDeck(deckState!);
        });
        panel.Children.Add(Ui.Note("以上修改仅作用于草稿，点击「保存」才会写入。"));
        dialog.ShowDialog();
    }
}
