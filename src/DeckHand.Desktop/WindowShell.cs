using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace DeckHand;
public partial class MainWindow
{
    ScrollViewer? pageScroll;
    ColumnDefinition inspectorColumn = new() { Width = new GridLength(0) };
    readonly StackPanel inspector = new() { Margin = new Thickness(0) };
    readonly Border inspectorCard = new() { Margin = new Thickness(14, 0, 0, 0), Padding = new Thickness(18, 16, 18, 16), CornerRadius = new CornerRadius(16), BorderThickness = new Thickness(1), VerticalAlignment = VerticalAlignment.Top };
    readonly StackPanel paletteItems = new() { Orientation = Orientation.Horizontal };
    readonly ScrollViewer palette = new() { VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto };
    readonly Border paletteBar = new() { Padding = new Thickness(16, 10, 16, 10), BorderThickness = new Thickness(0, 1, 0, 0), Visibility = Visibility.Collapsed };
    Border? statusPill;
    FrameworkElement BuildShell()
    {
        Background = Ui.Brush(Theme.Canvas); Foreground = Ui.Brush(Theme.Text); FontFamily = Theme.UiFont; FontSize = 13;
        var root = new Grid();
        root.Children.Add(Theme.Backdrop());
        var dock = new DockPanel();
        root.Children.Add(dock);
        chrome = new Border { Background = Theme.Tint(Theme.Chrome, 0xD8), Padding = new Thickness(16, 12, 16, 10), BorderBrush = Ui.Brush(Theme.Line), BorderThickness = new Thickness(0, 0, 0, 1) };
        chrome.MouseLeftButtonDown += (_, e) => { if (e.ClickCount == 1 && kiosk) DragMove(); };
        var header = new StackPanel();
        var toolbar = new DockPanel();
        var tools = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
        DockPanel.SetDock(tools, Dock.Right);
        var edit = Ui.IconButton("\uE70F", "编辑布局", () =>
        {
            if (deckState == null) return;
            if (deckEditing) return;
            editBase = deckSession.Profile; deck = editBase; deckEditing = true; ShowDeck(deckState);
        });
        var studio = Ui.IconButton("\uE713", "工作室", () => App.ShowStudio(client));
        var more = Ui.IconButton("\uE712", "窗口与应用");
        var menu = new ContextMenu();
        void Item(string text, Action action) { var item = new MenuItem { Header = text }; item.Click += (_, _) => action(); menu.Items.Add(item); }
        Item("在独立窗口中打开此页", OpenDeckWindow);
        var placement = new MenuItem { Header = "放置窗口" }; menu.Items.Add(placement);
        var placements = new[] { ("上半屏", 1), ("下半屏", 2), ("左半屏", 3), ("右半屏", 4), ("工作区", 5) };
        foreach (var (label, z) in placements) { var item = new MenuItem { Header = label }; item.Click += (_, _) => PlaceZone(z); placement.Items.Add(item); }
        Item("副屏模式", () => SetKiosk(true));
        Item("退出副屏模式", () => SetKiosk(false));
        var gesture = new MenuItem { Header = "启用触摸切页", IsCheckable = true };
        gesture.Click += (_, _) => touch.IsChecked = gesture.IsChecked;
        menu.Items.Add(gesture);
        menu.Items.Add(new Separator());
        Item("重新连接后台", async () => { try { await client.EnsureStarted(); await Render(); } catch (Exception ex) { ShowStatus(ex.Message, true); } });
        Item("退出应用与后台", () => App.ExitApp(client));
        more.Click += (_, _) => { gesture.IsChecked = touch.IsChecked == true; menu.PlacementTarget = more; menu.Placement = System.Windows.Controls.Primitives.PlacementMode.Bottom; menu.IsOpen = true; };
        tools.Children.Add(edit); tools.Children.Add(studio); tools.Children.Add(more);
        toolbar.Children.Add(tools);

        var identity = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 12, 0) };
        identity.Children.Add(Theme.Logo(22));
        identity.Children.Add(new TextBlock { Text = "DeckHand", FontFamily = Theme.Numeric, FontSize = 17, FontWeight = FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(10, 0, 0, 0), TextWrapping = TextWrapping.NoWrap });
        DockPanel.SetDock(identity, Dock.Left);
        toolbar.Children.Add(identity);

        statusPill = new Border
        {
            HorizontalAlignment = HorizontalAlignment.Left, VerticalAlignment = VerticalAlignment.Center, Cursor = Cursors.Hand,
            CornerRadius = new CornerRadius(11), Padding = new Thickness(5, 2, 10, 2), Background = Theme.Tint("#FFFFFF", 0x08),
            BorderBrush = Ui.Brush(Theme.Line), BorderThickness = new Thickness(1),
            Child = new DockPanel { Children = { statusDot, statusLabel } }
        };
        DockPanel.SetDock(statusDot, Dock.Left);
        statusPill.MouseLeftButtonUp += (_, _) => status.Visibility = status.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
        toolbar.Children.Add(statusPill);

        pageStrip = new WrapPanel { Margin = new Thickness(0, 10, 0, 0) };
        header.Children.Add(toolbar);
        header.Children.Add(pageStrip);
        chrome.Child = header;
        DockPanel.SetDock(chrome, Dock.Top);
        dock.Children.Add(chrome);

        DockPanel.SetDock(status, Dock.Bottom);
        dock.Children.Add(status);
        palette.Content = paletteItems;
        paletteBar.Background = Theme.Tint(Theme.Chrome, 0xE6);
        paletteBar.BorderBrush = Ui.Brush(Theme.Line);
        paletteBar.Child = palette;
        DockPanel.SetDock(paletteBar, Dock.Bottom);
        dock.Children.Add(paletteBar);

        var body = new Grid { Margin = new Thickness(16, 14, 16, 12) };
        body.ColumnDefinitions.Add(new ColumnDefinition());
        body.ColumnDefinitions.Add(inspectorColumn);
        content.Children.Add(deckRoot);
        pageScroll = new ScrollViewer { Content = content, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        pageScroll.SizeChanged += (_, _) => { UpdateInspectorLayout(); ResizeDeck(); };
        pageScroll.ScrollChanged += (_, e) => { if (e.ViewportWidthChange != 0) ResizeDeck(); };
        body.Children.Add(pageScroll);
        inspector.Visibility = Visibility.Collapsed;
        inspectorCard.Background = Theme.CardFill(Theme.Accent, 0x10);
        inspectorCard.BorderBrush = Theme.CardEdge(Theme.Accent, 0x50);
        inspectorCard.Child = inspector;
        var inspectorScroll = new ScrollViewer { Content = inspectorCard, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        Grid.SetColumn(inspectorScroll, 1);
        body.Children.Add(inspectorScroll);
        dock.Children.Add(body);
        return root;
    }
    /// <summary>Header accent: a lit underline while the layout is being edited.</summary>
    void MarkEditing()
    {
        if (chrome == null) return;
        chrome.BorderBrush = deckEditing ? Theme.Gradient(Theme.Accent, Theme.Accent2, 0) : Ui.Brush(Theme.Line);
        chrome.BorderThickness = new Thickness(0, 0, 0, deckEditing ? 2 : 1);
    }
    public void VerifyPreviewLayout()
    {
        if (!preview) throw new InvalidOperationException("仅供模拟布局检查");
        UpdateInspectorLayout();
        ResizeDeck();
        UpdateLayout();
        foreach (var (widget, view) in deckViews)
            if (Canvas.GetLeft(view) < 0 || Canvas.GetLeft(view) + view.ActualWidth > deckCanvas.Width + 1) throw new InvalidOperationException("模块超过主页宽度");
    }
}
