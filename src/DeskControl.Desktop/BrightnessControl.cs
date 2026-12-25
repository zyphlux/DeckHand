using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;

namespace DeskControl;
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
    long revision;
    public BrightnessControl(string label, double value, Func<double, Task<double>> write, bool compact = true)
    {
        this.write = write;
        confirmed = Math.Clamp(value, 0, 100);
        Margin = new Thickness(0, compact?4:12, 0, compact?2:6);
        valueText.FontWeight = FontWeights.SemiBold;
        valueText.FontSize = compact ? 22 : 13;
        var heading = new DockPanel();
        DockPanel.SetDock(valueText, Dock.Right);
        heading.Children.Add(valueText);
        heading.Children.Add(new TextBlock { Text = label, FontSize = compact ? 11 : 13, Foreground = Ui.Brush("#A5B5C8"), VerticalAlignment = VerticalAlignment.Center });
        Children.Add(heading);
        slider = new Slider { Minimum = 0, Maximum = 100, TickFrequency = 1, IsSnapToTickEnabled = true, Value = confirmed, Margin = new Thickness(0, 4, 0, 0), MinHeight = 28 };
        System.Windows.Automation.AutomationProperties.SetName(slider, label);
        result.FontSize = 11; result.Margin = new Thickness(0); result.Foreground = Ui.Brush("#FFACAC");
        Children.Add(slider); Children.Add(result);
        valueText.Text = $"{confirmed:F0} / 100";
        slider.ValueChanged += (_, _) =>
        {
            if (updating) return;
            revision++; pending = true;
            valueText.Text = $"{slider.Value:F0} / 100";
            result.Text = "";
            slider.Opacity = 0.7;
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
                valueText.Text = $"{confirmed:F0} / 100";
                result.Text = "";
                slider.Opacity = 1;
            }
        }
        catch (Exception)
        {
            if (!detached && revision == version)
            {
                result.Text = $"未写入 · 仍为 {confirmed:F0}";
                slider.Opacity = 1;
            }
        }
        finally { executing = false; if (pending && !detached) timer.Start(); }
    }
}
