using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;

namespace DeckHand;
static class Ui
{
    public static readonly FontFamily IconFont=new("Segoe Fluent Icons, Segoe MDL2 Assets, Segoe UI Symbol, Segoe UI");
    public static Brush Brush(string value)=>Theme.Brush(value);
    public static Style Style(string key)=>(Style)Application.Current.FindResource(key);
    public static Button Button(string label,Action action)
    {
        var b=new Button {Content=label,HorizontalAlignment=HorizontalAlignment.Left};
        b.Click+=(_,_)=>action();
        return b;
    }
    public static Button Add(Panel panel,string label,Action action){var b=Button(label,action);panel.Children.Add(b);return b;}
    /// <summary>Button with a leading glyph, e.g. "▶ 执行".</summary>
    public static Button GlyphButton(string glyph,string label,Action action,string? style=null)
    {
        var b=new Button {HorizontalAlignment=HorizontalAlignment.Left,Content=new StackPanel {Orientation=Orientation.Horizontal,Children={Glyph(glyph,12,null,true),new TextBlock {Text=label,Margin=new Thickness(8,0,0,0)}}}};
        if(style!=null)b.Style=Style(style);
        b.Click+=(_,_)=>action();
        return b;
    }
    public static Button IconButton(string glyph,string tip,Action? action=null,double size=14)
    {
        var b=new Button {Content=Glyph(glyph,size,null,true),ToolTip=tip,Style=Style("IconButton")};
        System.Windows.Automation.AutomationProperties.SetName(b,tip);
        if(action!=null)b.Click+=(_,_)=>action();
        return b;
    }
    public static void Text(Panel panel,string text)=>panel.Children.Add(new TextBlock {Text=text});
    /// <summary>Small muted form label.</summary>
    public static TextBlock Label(string text)=>new(){Text=text,FontSize=12,Foreground=Brush(Theme.Muted),Margin=new Thickness(0,8,0,6)};
    public static TextBlock Note(string text)=>new(){Text=text,Foreground=Brush(Theme.Muted),FontSize=12,Margin=new Thickness(0,4,0,10),LineHeight=19};
    public static void Note(Panel panel,string text)=>panel.Children.Add(Note(text));
    /// <summary>Warning row with a glyph, used when a device is missing or a read failed.</summary>
    public static FrameworkElement Notice(string text,string color=Theme.Warn)
    {
        var row=new DockPanel {Margin=new Thickness(0,4,0,8)};
        var icon=Glyph("\uE7BA",13,color);icon.Margin=new Thickness(0,2,8,0);icon.VerticalAlignment=VerticalAlignment.Top;
        DockPanel.SetDock(icon,Dock.Left);row.Children.Add(icon);
        row.Children.Add(new TextBlock {Text=text,FontSize=12,Foreground=Brush(Theme.Muted),Margin=new Thickness(0),LineHeight=18});
        return row;
    }
    /// <param name="inherit">Leave Foreground unset so the glyph follows its button's colour.</param>
    public static TextBlock Glyph(string glyph,double size=18,string? color=null,bool inherit=false)
    {
        var t=new TextBlock {Text=glyph,FontFamily=IconFont,FontSize=size,Margin=new Thickness(0),HorizontalAlignment=HorizontalAlignment.Center,VerticalAlignment=VerticalAlignment.Center,TextWrapping=TextWrapping.NoWrap};
        // Inside buttons the implicit TextBlock style leaves Foreground unset, so an unset glyph inherits the button colour.
        if(!inherit||color!=null)t.Foreground=Brush(color??Theme.Text);
        return t;
    }
    /// <summary>Glyph inside a tinted rounded tile.</summary>
    public static Border GlyphTile(string glyph,string color,double size=30)=>new()
    {
        Width=size,Height=size,CornerRadius=new CornerRadius(size*0.3),Background=Theme.Tint(color,0x1E),BorderBrush=Theme.Tint(color,0x38),BorderThickness=new Thickness(1),
        VerticalAlignment=VerticalAlignment.Center,Child=Glyph(glyph,size*0.45,color)
    };
    public static string KindGlyph(string kind)=>kind switch
    {
        "output-volume"=>"\uE767","input-volume"=>"\uE720","audio-device"=>"\uE8D6","audio-cycle"=>"\uE8EE",
        "display-brightness"=>"\uE706","display-sdr"=>"\uE7F4","action"=>"\uE8A5",
        "scene"=>"\uE945","bluetooth"=>"\uE8EA","clock"=>"\uE121",
        "performance"=>"\uE9D9","note"=>"\uE70B",_=>"\uE80F"
    };
    public static string KindName(string kind)=>kind switch
    {
        "output-volume"=>"输出音量","input-volume"=>"麦克风","audio-device"=>"切换输出","audio-cycle"=>"循环输出",
        "display-brightness"=>"硬件亮度","display-sdr"=>"SDR 亮度","action"=>"快捷操作",
        "scene"=>"场景","bluetooth"=>"蓝牙音频","clock"=>"时钟",
        "performance"=>"CPU / 内存","note"=>"文字",_=>kind
    };
    public static string Accent(string name)=>name switch{"blue"=>"#6AA8FF","violet"=>"#A88BFF","amber"=>"#FFC46B",_=>Theme.Accent};
    public static StackPanel Card(WrapPanel cards,string title,string? glyph=null,string accent=Theme.Accent)
    {
        var panel=new StackPanel();
        var heading=new DockPanel {Margin=new Thickness(0,0,0,14)};
        if(glyph!=null){var tile=GlyphTile(glyph,accent,30);tile.Margin=new Thickness(0,0,12,0);DockPanel.SetDock(tile,Dock.Left);heading.Children.Add(tile);}
        heading.Children.Add(new TextBlock {Text=title,FontSize=15,FontWeight=FontWeights.SemiBold,VerticalAlignment=VerticalAlignment.Center,Margin=new Thickness(0)});
        panel.Children.Add(heading);
        cards.Children.Add(new Border {Child=panel,Padding=new Thickness(20,18,20,16),Margin=new Thickness(0,0,14,14),CornerRadius=new CornerRadius(16),Background=Theme.CardFill(accent,0x14),BorderBrush=Theme.CardEdge(accent,0x55),BorderThickness=new Thickness(1)});
        return panel;
    }
    public static StackPanel Editor(Panel parent,string heading)
    {
        var body=new StackPanel {Margin=new Thickness(0,4,0,0)};parent.Children.Add(new Expander {Header=heading,Content=body});return body;
    }
    public static TextBox Field(Panel panel,string label,string value)
    {
        panel.Children.Add(Label(label));var box=new TextBox {Text=value,Margin=new Thickness(0,0,0,6)};panel.Children.Add(box);return box;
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
