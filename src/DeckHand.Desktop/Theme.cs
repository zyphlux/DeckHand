using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Shapes;

namespace DeckHand;

/// <summary>Visual language for DeckHand: palette, typography, surfaces and the brand mark.</summary>
static class Theme
{
    public const string Canvas = "#0A0D13", Chrome = "#0D1118", Surface = "#121824", SurfaceHigh = "#182031", Input = "#0C1119",
        Hover = "#1F293C", Line = "#232D3E", LineStrong = "#33405A", Text = "#E8EEF7", Muted = "#8D9AB0", Faint = "#5D6A80",
        Accent = "#5EF2C9", Accent2 = "#6AA8FF", Danger = "#FF7D8E", Warn = "#FFC46B";

    public static readonly FontFamily UiFont = new("Segoe UI, Microsoft YaHei UI");
    /// <summary>DIN-style face for numeric readouts and the wordmark.</summary>
    public static readonly FontFamily Numeric = new("Bahnschrift, Segoe UI, Microsoft YaHei UI");
    public static readonly FontFamily Mono = new("Cascadia Mono, Consolas, Microsoft YaHei UI");

    static readonly Dictionary<string, SolidColorBrush> cache = [];
    public static Color ColorOf(string value) => (Color)ColorConverter.ConvertFromString(value);
    public static SolidColorBrush Brush(string value)
    {
        if (cache.TryGetValue(value, out var hit)) return hit;
        var brush = new SolidColorBrush(ColorOf(value)); brush.Freeze(); cache[value] = brush; return brush;
    }
    public static Color Alpha(string value, byte alpha) { var c = ColorOf(value); c.A = alpha; return c; }
    public static SolidColorBrush Tint(string value, byte alpha) { var b = new SolidColorBrush(Alpha(value, alpha)); b.Freeze(); return b; }

    public static Brush Gradient(string from, string to, double angle = 45)
    {
        var radians = angle * Math.PI / 180;
        var brush = new LinearGradientBrush(ColorOf(from), ColorOf(to), new Point(0.5 - Math.Cos(radians) / 2, 0.5 - Math.Sin(radians) / 2), new Point(0.5 + Math.Cos(radians) / 2, 0.5 + Math.Sin(radians) / 2));
        brush.Freeze(); return brush;
    }
    public static Brush AccentGradient => Gradient(Accent, Accent2);

    /// <summary>Second stop paired with each widget accent so every fill is a gradient.</summary>
    public static string PairOf(string accent) => accent switch
    {
        "#6AA8FF" => "#A88BFF", "#A88BFF" => "#FF8BD1", "#FFC46B" => "#FF8B6B", _ => Accent2
    };

    /// <summary>Card fill: dark vertical gradient with a faint accent glow in the top-left corner.</summary>
    public static Brush CardFill(string accent, byte glow = 0x1C)
    {
        var group = new DrawingGroup();
        var full = new RectangleGeometry(new Rect(0, 0, 1, 1));
        group.Children.Add(new GeometryDrawing(new LinearGradientBrush(ColorOf("#151C29"), ColorOf("#0F141D"), 90), null, full));
        group.Children.Add(new GeometryDrawing(new RadialGradientBrush(Alpha(accent, glow), Alpha(accent, 0)) { Center = new Point(0, 0), GradientOrigin = new Point(0, 0), RadiusX = 0.9, RadiusY = 1.1 }, null, full));
        var brush = new DrawingBrush(group) { Stretch = Stretch.Fill }; brush.Freeze(); return brush;
    }
    /// <summary>Edge light: accent on the top-left fading into a neutral hairline.</summary>
    public static Brush CardEdge(string accent, byte strength = 0x70)
    {
        var brush = new LinearGradientBrush { StartPoint = new Point(0, 0), EndPoint = new Point(1, 1) };
        brush.GradientStops.Add(new GradientStop(Alpha(accent, strength), 0));
        brush.GradientStops.Add(new GradientStop(ColorOf(Line), 0.42));
        brush.GradientStops.Add(new GradientStop(ColorOf("#1A2230"), 1));
        brush.Freeze(); return brush;
    }

    /// <summary>Full-window backdrop: base colour, two soft glows and a faint dot grid.</summary>
    public static FrameworkElement Backdrop()
    {
        var grid = new Grid { Background = Brush(Canvas), IsHitTestVisible = false };
        grid.Children.Add(new Rectangle { Fill = new RadialGradientBrush(Alpha(Accent, 0x16), Alpha(Accent, 0)) { Center = new Point(0.08, -0.05), GradientOrigin = new Point(0.08, -0.05), RadiusX = 0.75, RadiusY = 0.7 } });
        grid.Children.Add(new Rectangle { Fill = new RadialGradientBrush(Alpha("#7B6BFF", 0x12), Alpha("#7B6BFF", 0)) { Center = new Point(1.02, 1.05), GradientOrigin = new Point(1.02, 1.05), RadiusX = 0.7, RadiusY = 0.75 } });
        var dots = new DrawingGroup();
        dots.Children.Add(new GeometryDrawing(Brushes.Transparent, null, new RectangleGeometry(new Rect(0, 0, 24, 24))));
        dots.Children.Add(new GeometryDrawing(Tint("#FFFFFF", 0x0B), null, new EllipseGeometry(new Point(1, 1), 0.9, 0.9)));
        grid.Children.Add(new Rectangle { Fill = new DrawingBrush(dots) { TileMode = TileMode.Tile, Viewport = new Rect(0, 0, 24, 24), ViewportUnits = BrushMappingMode.Absolute, Stretch = Stretch.None } });
        return grid;
    }

    /// <summary>Small uppercase label used above titles, e.g. "AUDIO".</summary>
    public static TextBlock Overline(string text, string? color = null) => new()
    {
        Text = text, FontFamily = Mono, FontSize = 10.5, Foreground = Brush(color ?? Accent), Margin = new Thickness(0, 0, 0, 2), TextWrapping = TextWrapping.NoWrap
    };

    /// <summary>Rounded chip, e.g. "HDR", "Ctrl+Shift+S", "3 步".</summary>
    public static Border Chip(string text, string? color = null, bool mono = true) => new()
    {
        CornerRadius = new CornerRadius(6), Padding = new Thickness(7, 2, 7, 2), Margin = new Thickness(0, 0, 6, 0),
        Background = Tint(color ?? Muted, 0x1C), BorderBrush = Tint(color ?? Muted, 0x40), BorderThickness = new Thickness(1),
        VerticalAlignment = VerticalAlignment.Center,
        Child = new TextBlock { Text = text, FontFamily = mono ? Mono : UiFont, FontSize = 11, Foreground = Brush(color ?? Muted), Margin = new Thickness(0), TextWrapping = TextWrapping.NoWrap }
    };

    /// <summary>Status dot with a soft halo.</summary>
    public static Grid Dot(string color, double size = 8)
    {
        var grid = new Grid { Width = size * 2.2, Height = size * 2.2, VerticalAlignment = VerticalAlignment.Center };
        grid.Children.Add(new Ellipse { Fill = new RadialGradientBrush(Alpha(color, 0x60), Alpha(color, 0)) });
        grid.Children.Add(new Ellipse { Width = size, Height = size, Fill = Brush(color) });
        return grid;
    }
    public static void SetDot(Grid dot, string color)
    {
        if (dot.Children[0] is Ellipse halo) halo.Fill = new RadialGradientBrush(Alpha(color, 0x60), Alpha(color, 0));
        if (dot.Children[1] is Ellipse core) core.Fill = Brush(color);
    }

    // ---- Brand mark: a gradient tile holding a 2×2 key deck with one lit key. ----
    static Drawing LogoDrawing()
    {
        var group = new DrawingGroup();
        group.Children.Add(new GeometryDrawing(Gradient(Accent, Accent2), null, new RectangleGeometry(new Rect(0, 0, 64, 64), 18, 18)));
        group.Children.Add(new GeometryDrawing(new LinearGradientBrush(Color.FromArgb(0x40, 255, 255, 255), Color.FromArgb(0, 255, 255, 255), 90), null, new RectangleGeometry(new Rect(0, 0, 64, 32), 18, 18)));
        var dark = Brush("#071A22");
        foreach (var (x, y, lit) in new[] { (15.0, 15.0, false), (34.0, 15.0, true), (15.0, 34.0, false), (34.0, 34.0, false) })
            group.Children.Add(new GeometryDrawing(lit ? Brush("#F4FFFC") : dark, null, new RectangleGeometry(new Rect(x, y, 15, 15), 4.5, 4.5)));
        group.Freeze(); return group;
    }
    static ImageSource? logo;
    public static ImageSource LogoImage => logo ??= Freeze(new DrawingImage(LogoDrawing()));
    static T Freeze<T>(T value) where T : Freezable { value.Freeze(); return value; }
    public static Image Logo(double size) => new() { Source = LogoImage, Width = size, Height = size, VerticalAlignment = VerticalAlignment.Center };

    public static BitmapSource RenderLogo(int pixels)
    {
        var visual = new DrawingVisual();
        using (var context = visual.RenderOpen()) { context.PushTransform(new ScaleTransform(pixels / 64d, pixels / 64d)); context.DrawDrawing(LogoDrawing()); }
        var bitmap = new RenderTargetBitmap(pixels, pixels, 96, 96, PixelFormats.Pbgra32); bitmap.Render(visual); bitmap.Freeze();
        return bitmap;
    }
    static BitmapSource? windowIcon;
    public static BitmapSource WindowIcon => windowIcon ??= RenderLogo(64);

    /// <summary>Tray icon built from the brand mark. Caller owns the returned handle.</summary>
    public static (System.Drawing.Icon Icon, IntPtr Handle) CreateTrayIcon(int pixels = 32)
    {
        var encoder = new PngBitmapEncoder(); encoder.Frames.Add(BitmapFrame.Create(RenderLogo(pixels)));
        using var stream = new MemoryStream(); encoder.Save(stream); stream.Position = 0;
        using var bitmap = new System.Drawing.Bitmap(stream);
        var handle = bitmap.GetHicon();
        return (System.Drawing.Icon.FromHandle(handle), handle);
    }
    [DllImport("user32.dll")] public static extern bool DestroyIcon(IntPtr handle);

    // ---- Native chrome: dark title bar tinted to match the app (Windows 11; dark mode only on Windows 10). ----
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr hwnd, int attribute, ref int value, int size);
    static int ColorRef(string value) { var c = ColorOf(value); return c.R | c.G << 8 | c.B << 16; }
    public static void ApplyChrome(Window window, string caption = Chrome)
    {
        window.Icon ??= WindowIcon;
        void Apply()
        {
            var handle = new WindowInteropHelper(window).Handle;
            if (handle == IntPtr.Zero) return;
            int dark = 1, captionColor = ColorRef(caption), border = ColorRef(Line), text = ColorRef(Text);
            DwmSetWindowAttribute(handle, 20, ref dark, sizeof(int));
            DwmSetWindowAttribute(handle, 35, ref captionColor, sizeof(int));
            DwmSetWindowAttribute(handle, 34, ref border, sizeof(int));
            DwmSetWindowAttribute(handle, 36, ref text, sizeof(int));
        }
        if (new WindowInteropHelper(window).Handle != IntPtr.Zero) Apply();
        else window.SourceInitialized += (_, _) => Apply();
    }
}
