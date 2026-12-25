using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media.Animation;
using System.Windows.Media.Effects;

namespace DeckHand;
/// <summary>Quick-control panel shown above the tray icon.</summary>
sealed class FlyoutWindow : Window
{
    readonly HostClient client;
    readonly StackPanel body = new() { Margin = new Thickness(18, 16, 18, 16) };
    readonly Border panel;
    bool force;
    public FlyoutWindow(HostClient client)
    {
        this.client = client;
        Title = "DeckHand";
        Width = 356; MinWidth = 300; SizeToContent = SizeToContent.Height;
        WindowStyle = WindowStyle.None; AllowsTransparency = true; ResizeMode = ResizeMode.NoResize; ShowInTaskbar = false; Topmost = true;
        Background = System.Windows.Media.Brushes.Transparent; Foreground = Ui.Brush(Theme.Text); FontFamily = Theme.UiFont; FontSize = 13;
        panel = new Border
        {
            Margin = new Thickness(14), CornerRadius = new CornerRadius(18), BorderThickness = new Thickness(1),
            Background = Theme.CardFill(Theme.Accent, 0x22), BorderBrush = Theme.CardEdge(Theme.Accent, 0x90),
            Effect = new DropShadowEffect { BlurRadius = 28, ShadowDepth = 6, Direction = 270, Opacity = 0.55, Color = System.Windows.Media.Colors.Black },
            Child = new ScrollViewer { Content = body, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, MaxHeight = 520 }
        };
        Content = panel;
        Deactivated += (_, _) => { if (!force) Hide(); };
        client.StateChanged += OnState;
        Closed += (_, _) => client.StateChanged -= OnState;
        PreviewKeyDown += (_, e) => { if (e.Key == Key.Escape) Hide(); };
    }
    void OnState(StateEnvelope _state) => Dispatcher.InvokeAsync(() => { if (IsVisible) _ = Render(); });
    public async void ShowNearTray()
    {
        var work = SystemParameters.WorkArea;
        Left = Math.Max(work.Left, work.Right - Width - 4);
        Top = Math.Max(work.Top, work.Bottom - 440);
        Show(); Activate();
        await Render();
        Top = Math.Max(work.Top, work.Bottom - ActualHeight - 4);
        // Rise-in: slide up a few pixels while fading in.
        var shift = new System.Windows.Media.TranslateTransform(0, 14); panel.RenderTransform = shift;
        var ease = new CubicEase { EasingMode = EasingMode.EaseOut };
        shift.BeginAnimation(System.Windows.Media.TranslateTransform.YProperty, new DoubleAnimation(14, 0, TimeSpan.FromMilliseconds(200)) { EasingFunction = ease });
        panel.BeginAnimation(OpacityProperty, new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(160)));
    }
    public void ForceClose() { force = true; Close(); }
    /// <summary>Layout-test hook: fills the panel without showing the window.</summary>
    public Task RenderPreview() => Render();
    async Task Render()
    {
        body.Children.Clear();
        var header = new DockPanel { Margin = new Thickness(0, 0, 0, 14) };
        var studio = Ui.IconButton("\uE713", "打开工作室", () => { Hide(); App.ShowStudio(client); }, 13); studio.Foreground = Ui.Brush(Theme.Muted);
        var deck = Ui.IconButton("\uE8A7", "打开控制面", () => { Hide(); App.ShowControl(client); }, 13); deck.Foreground = Ui.Brush(Theme.Muted);
        DockPanel.SetDock(studio, Dock.Right); DockPanel.SetDock(deck, Dock.Right);
        header.Children.Add(studio); header.Children.Add(deck);
        var title = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
        title.Children.Add(Theme.Logo(22));
        var words = new StackPanel { Margin = new Thickness(10, 0, 0, 0) };
        words.Children.Add(new TextBlock { Text = "快速控制", FontWeight = System.Windows.FontWeights.SemiBold, FontSize = 14, Margin = new Thickness(0) });
        words.Children.Add(new TextBlock { Text = DateTime.Now.ToString("HH:mm"), FontFamily = Theme.Mono, FontSize = 10.5, Foreground = Ui.Brush(Theme.Faint), Margin = new Thickness(0) });
        title.Children.Add(words);
        header.Children.Add(title);
        body.Children.Add(header);
        try
        {
            var state = client.State?.Devices ?? await client.Refresh();
            var output = state.Audio.Devices.FirstOrDefault(d => d.IsDefault);
            body.Children.Add(Theme.Overline("OUTPUT"));
            if (output != null && state.Audio.Error == null)
            {
                var device = new DockPanel { Margin = new Thickness(0, 0, 0, 2) };
                var mute = Ui.IconButton(state.Audio.Muted ? "\uE74F" : "\uE767", state.Audio.Muted ? "取消静音" : "静音", null, 14);
                mute.MinWidth = 32; mute.MinHeight = 30; mute.Margin = new Thickness(8, 0, -6, 0);
                if (state.Audio.Muted) { mute.Foreground = Ui.Brush(Theme.Danger); mute.Background = Theme.Tint(Theme.Danger, 0x1C); }
                mute.Click += async (_, _) => { try { await client.Send("audio.mute.set", value: state.Audio.Muted ? 0 : 1); await Render(); } catch (Exception ex) { body.Children.Add(Ui.Notice(ex.Message, Theme.Danger)); } };
                DockPanel.SetDock(mute, Dock.Right); device.Children.Add(mute);
                device.Children.Add(new TextBlock { Text = output.Name, FontSize = 12, Foreground = Ui.Brush(Theme.Muted), VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap, Margin = new Thickness(0) });
                body.Children.Add(device);
                body.Children.Add(new BrightnessControl("主音量", state.Audio.Volume * 100, v => client.Set("audio.volume.set", "", v)));
            }
            else body.Children.Add(Ui.Notice(state.Audio.Error ?? "没有默认输出"));
            var screens = state.Displays.Where(d => d.BrightnessSupported).ToList();
            var displaysLabel = Theme.Overline("DISPLAYS"); displaysLabel.Margin = new Thickness(0, 14, 0, 2);
            body.Children.Add(displaysLabel);
            foreach (var display in screens)
            {
                double percent = 100d * (display.Current - display.Minimum) / Math.Max(1, display.Maximum - display.Minimum);
                body.Children.Add(new BrightnessControl(display.Name, percent, v => client.Set("display.brightness.set", display.Id, v), accent: Theme.Accent2));
            }
            if (screens.Count == 0) body.Children.Add(Ui.Notice("没有可调节硬件亮度的屏幕。"));
        }
        catch (Exception ex) { body.Children.Add(Ui.Notice(ex.Message, Theme.Danger)); }
    }
}
