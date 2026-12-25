using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace DeskControl;
public partial class MainWindow
{
    ScrollViewer? pageScroll;
    ColumnDefinition inspectorColumn = new() { Width = new GridLength(0) };
    readonly StackPanel inspector = new() { Margin = new Thickness(12, 0, 0, 0) };
    readonly StackPanel paletteItems = new() { Orientation = Orientation.Horizontal };
    readonly ScrollViewer palette = new() { VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, Height = 52 };
    FrameworkElement BuildShell()
    {
        Background = Ui.Brush("#10151D"); Foreground = Ui.Brush("#EDF3FA"); FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI"); FontSize = 13;
        var root = new DockPanel { Background = Background };
        chrome = new Border { Background = Ui.Brush("#141C27"), Padding = new Thickness(12, 10, 12, 8), BorderBrush = Ui.Brush("#223044"), BorderThickness = new Thickness(0, 0, 0, 1) };
        chrome.MouseLeftButtonDown += (_, e) => { if (e.ClickCount == 1 && kiosk) DragMove(); };
        var header = new StackPanel();
        var toolbar = new DockPanel { LastChildFill = false };
        var tools = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
        DockPanel.SetDock(tools, Dock.Right);
        var edit = IconButton("\uE70F", "编辑布局", () =>
        {
            if (deckState == null) return;
            if (deckEditing) return;
            editBase = deckSession.Profile; deck = editBase; deckEditing = true; ShowDeck(deckState);
        });
        var studio = IconButton("\uE713", "工作室", () => App.ShowStudio(client));
        var more = IconButton("\uE712", "窗口与应用", () => { });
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
        more.Click += (_, _) => { gesture.IsChecked = touch.IsChecked == true; menu.PlacementTarget = more; menu.IsOpen = true; };
        tools.Children.Add(edit); tools.Children.Add(studio); tools.Children.Add(more);
        toolbar.Children.Add(tools);
        var identity = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 12, 0) };
        statusDot.MouseLeftButtonUp += (_, _) => status.Visibility = status.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
        identity.Children.Add(statusDot);
        identity.Children.Add(new TextBlock { Text = "Desk Control", FontWeight = FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0) });
        DockPanel.SetDock(identity, Dock.Left);
        toolbar.Children.Add(identity);
        pageStrip = new WrapPanel { Margin = new Thickness(0, 6, 0, 0) };
        header.Children.Add(toolbar);
        header.Children.Add(pageStrip);
        chrome.Child = header;
        DockPanel.SetDock(chrome, Dock.Top);
        root.Children.Add(chrome);
        DockPanel.SetDock(status, Dock.Bottom);
        root.Children.Add(status);
        palette.Content = paletteItems;
        palette.Margin = new Thickness(8, 4, 8, 8);
        palette.Visibility = Visibility.Collapsed;
        DockPanel.SetDock(palette, Dock.Bottom);
        root.Children.Add(palette);
        var body = new Grid { Margin = new Thickness(12, 10, 12, 10) };
        body.ColumnDefinitions.Add(new ColumnDefinition());
        body.ColumnDefinitions.Add(inspectorColumn);
        content.Children.Add(deckRoot);
        pageScroll = new ScrollViewer { Content = content, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        pageScroll.SizeChanged += (_, _) => { UpdateInspectorLayout(); ResizeDeck(); };
        pageScroll.ScrollChanged += (_, e) => { if (e.ViewportWidthChange != 0) ResizeDeck(); };
        body.Children.Add(pageScroll);
        inspector.Visibility = Visibility.Collapsed;
        var inspectorScroll = new ScrollViewer { Content = inspector, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        Grid.SetColumn(inspectorScroll, 1);
        body.Children.Add(inspectorScroll);
        root.Children.Add(body);
        return root;
    }
    Button IconButton(string glyph, string tip, Action action)
    {
        var b = new Button { Content = Ui.Glyph(glyph, 14), MinWidth = 36, MinHeight = 32, Padding = new Thickness(6, 4, 6, 4), ToolTip = tip, Margin = new Thickness(4, 0, 0, 0) };
        b.Click += (_, _) => action();
        return b;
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
