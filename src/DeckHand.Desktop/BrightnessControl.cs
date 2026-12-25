using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;

namespace DeckHand;
/// <summary>Labelled 0–100 slider with a large numeric readout. Writes are debounced and confirmed by the host.</summary>
public sealed class BrightnessControl : StackPanel
{
    readonly Slider slider;
    readonly TextBlock valueText = new();
    readonly TextBlock result = new();
    readonly DispatcherTimer timer = new() { Interval = TimeSpan.FromMilliseconds(220) };
    readonly Func<double, Task<double>> write;
    bool executing, pending, detached, updating;
    double confirmed;
    public bool HasPendingWork => executing || pending;
    /// <summary>Last value confirmed by the host.</summary>
    public double Value => confirmed;
    /// <summary>Number currently shown in the readout.</summary>
    public string Readout => valueText.Text;
    long revision;
    /// <param name="dense">Single-line layout (slider + small readout, no label) for one-row deck tiles.</param>
    public BrightnessControl(string label, double value, Func<double, Task<double>> write, bool compact = true, string? accent = null, bool dense = false)
    {
        this.write = write;
        confirmed = Math.Clamp(value, 0, 100);
        Margin = dense ? new Thickness(0) : new Thickness(0, compact ? 2 : 10, 0, compact ? 0 : 4);
        valueText.FontFamily = Theme.Numeric;
        valueText.FontWeight = FontWeights.Light;
        valueText.FontSize = dense ? 20 : compact ? 30 : 26;
        valueText.Margin = new Thickness(0);
        valueText.TextWrapping = TextWrapping.NoWrap;
        var readout = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = dense ? VerticalAlignment.Center : VerticalAlignment.Bottom };
        readout.Children.Add(valueText);
        readout.Children.Add(new TextBlock { Text = "%", FontFamily = Theme.Numeric, FontSize = dense ? 11 : 13, Foreground = Ui.Brush(Theme.Faint), Margin = new Thickness(2, 0, 0, dense ? 3 : 5), VerticalAlignment = VerticalAlignment.Bottom });
        slider = new Slider { Minimum = 0, Maximum = 100, TickFrequency = 1, IsSnapToTickEnabled = true, SmallChange = 1, LargeChange = 10, Value = confirmed, Margin = new Thickness(0, dense ? 0 : 2, 0, 0), MinHeight = 28 };
        if (accent != null) slider.Foreground = Theme.Gradient(accent, Theme.PairOf(accent), 0);
        System.Windows.Automation.AutomationProperties.SetName(slider, label);
        result.FontSize = 11; result.Margin = new Thickness(0); result.Foreground = Ui.Brush(Theme.Danger); result.Visibility = Visibility.Collapsed;
        if (dense)
        {
            var row = new DockPanel();
            readout.MinWidth = 46; readout.Margin = new Thickness(12, 0, 0, 0);
            DockPanel.SetDock(readout, Dock.Right); row.Children.Add(readout);
            row.Children.Add(slider);
            ToolTip = label;
            Children.Add(row); Children.Add(result);
        }
        else
        {
            var heading = new DockPanel();
            DockPanel.SetDock(readout, Dock.Right);
            heading.Children.Add(readout);
            heading.Children.Add(new TextBlock { Text = label, FontSize = 12, Foreground = Ui.Brush(Theme.Muted), VerticalAlignment = VerticalAlignment.Bottom, Margin = new Thickness(0, 0, 8, 6), TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap });
            Children.Add(heading);
            Children.Add(slider); Children.Add(result);
        }
        valueText.Text = $"{confirmed:F0}";
        slider.ValueChanged += (_, _) =>
        {
            if (updating) return;
            revision++; pending = true;
            valueText.Text = $"{slider.Value:F0}";
            result.Text = ""; result.Visibility = Visibility.Collapsed;
            valueText.Opacity = 0.6;
            timer.Stop(); timer.Start();
        };
        timer.Tick += async (_, _) => { timer.Stop(); await Flush(); };
        Loaded += (_, _) => detached = false;
        Unloaded += (_, _) => { detached = true; pending = false; timer.Stop(); };
    }
    async Task Flush()
    {
        if (executing || !pending || detached) return;
        executing = true; pending = false;
        var version = revision; var value = slider.Value;
        try
        {
            confirmed = await write(value);
            if (!detached && revision == version)
            {
                updating = true; slider.Value = confirmed; updating = false;
                valueText.Text = $"{confirmed:F0}";
                result.Text = ""; result.Visibility = Visibility.Collapsed;
                valueText.Opacity = 1;
            }
        }
        catch (Exception)
        {
            if (!detached && revision == version)
            {
                result.Text = $"未写入 · 仍为 {confirmed:F0}"; result.Visibility = Visibility.Visible;
                valueText.Opacity = 1;
            }
        }
        finally { executing = false; if (pending && !detached) timer.Start(); }
    }
}
