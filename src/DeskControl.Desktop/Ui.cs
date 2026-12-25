using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;

namespace DeskControl;
static class Ui
{
    public static readonly FontFamily IconFont=new("Segoe MDL2 Assets, Segoe UI Symbol, Segoe UI");
    public static Brush Brush(string value)=>(Brush)new BrushConverter().ConvertFromString(value)!;
    public static Button Button(string label,Action action)
    {
        var b=new Button {Content=label,HorizontalAlignment=HorizontalAlignment.Left};
        b.Click+=(_,_)=>action();
        return b;
    }
    public static Button Add(Panel panel,string label,Action action){var b=Button(label,action);panel.Children.Add(b);return b;}
    public static void Text(Panel panel,string text)=>panel.Children.Add(new TextBlock {Text=text});
    public static TextBlock Note(string text)=>new(){Text=text,Foreground=Brush("#A5B5C8"),FontSize=12,Margin=new Thickness(0,4,0,10)};
    public static void Note(Panel panel,string text)=>panel.Children.Add(Note(text));
    public static TextBlock Glyph(string glyph,double size=18,string? color=null)=>new()
    {
        Text=glyph,FontFamily=IconFont,FontSize=size,Foreground=Brush(color??"#EDF3FA"),
        Margin=new Thickness(0),HorizontalAlignment=HorizontalAlignment.Center,TextWrapping=TextWrapping.NoWrap
    };
    public static string KindGlyph(string kind)=>kind switch
    {
        "output-volume"=>"\uE767","input-volume"=>"\uE720","audio-device"=>"\uE8D6",
        "display-brightness"=>"\uE706","display-sdr"=>"\uE7F4","action"=>"\uE8A5",
        "scene"=>"\uE945","bluetooth"=>"\uE8EA","clock"=>"\uE121",
        "performance"=>"\uE9D9","note"=>"\uE70B",_=>"\uE80F"
    };
    public static string KindName(string kind)=>kind switch
    {
        "output-volume"=>"输出音量","input-volume"=>"麦克风","audio-device"=>"切换输出",
        "display-brightness"=>"硬件亮度","display-sdr"=>"SDR 亮度","action"=>"快捷操作",
        "scene"=>"场景","bluetooth"=>"蓝牙音频","clock"=>"时钟",
        "performance"=>"CPU / 内存","note"=>"文字",_=>kind
    };
    public static string Accent(string name)=>name switch{"blue"=>"#82BBFF","violet"=>"#BFA3FF","amber"=>"#F2CA80",_=>"#79E2C5"};
    public static StackPanel Card(WrapPanel cards,string title)
    {
        var panel=new StackPanel();
        panel.Children.Add(new TextBlock {Text=title,FontSize=16,FontWeight=FontWeights.SemiBold,Margin=new Thickness(0,0,0,12)});
        cards.Children.Add(new Border {Child=panel,Padding=new Thickness(18),Margin=new Thickness(0,0,12,12),CornerRadius=new CornerRadius(14),Background=Brush("#1B2330"),BorderBrush=Brush("#303D4E"),BorderThickness=new Thickness(1)});
        return panel;
    }
    public static StackPanel Editor(Panel parent,string heading)
    {
        var body=new StackPanel {Margin=new Thickness(0,12,0,0)};parent.Children.Add(new Expander {Header=heading,Content=body});return body;
    }
    public static TextBox Field(Panel panel,string label,string value)
    {
        Text(panel,label);var box=new TextBox {Text=value,Margin=new Thickness(0,0,0,10)};panel.Children.Add(box);return box;
    }
    public static void VerifySliders(WrapPanel cards,double viewport)
    {
        foreach(var card in cards.Children.OfType<Border>())
        {
            if(card.ActualWidth>viewport+1)throw new InvalidOperationException("卡片超过可视区宽度");
            foreach(var control in LogicalTree(card).OfType<BrightnessControl>())
            foreach(var slider in control.Children.OfType<Slider>())
            {
                slider.ApplyTemplate();
                if(slider.Template.FindName("PART_Track",slider) is not System.Windows.Controls.Primitives.Track track || Math.Abs(track.Value-slider.Value)>0.01)
                    throw new InvalidOperationException("滑块模板未反映控制值");
            }
        }
    }
    public static IEnumerable<DependencyObject> LogicalTree(DependencyObject node)
    {
        yield return node;
        foreach(var child in LogicalTreeHelper.GetChildren(node).OfType<DependencyObject>())
            foreach(var nested in LogicalTree(child))yield return nested;
    }
    public static IEnumerable<TextBlock> Labels(DependencyObject root)=>LogicalTree(root).OfType<TextBlock>();
}
