using DeskControl;
using System.Reflection;
using System.Runtime.InteropServices;

int checks = 0;
void Equal(double expected, double actual) { checks++; if (Math.Abs(expected-actual) > 0.0001) throw new Exception($"Expected {expected}, got {actual}"); }
void Reject(Action action) { checks++; try { action(); } catch (ArgumentOutOfRangeException) { return; } throw new Exception("Invalid input accepted"); }
Equal(80, DisplayColor.PercentToNits(0));
Equal(160, DisplayColor.PercentToNits(20));
Equal(480, DisplayColor.PercentToNits(100));
Equal(25, Displays.PercentToRaw(50,0,50));
Equal(26, Displays.PercentToRaw(51,0,50));
Equal(10, Displays.PercentToRaw(0,10,90));
Equal(50, Displays.PercentToRaw(50,10,90));
Equal(90, Displays.PercentToRaw(100,10,90));
foreach (var value in new[] { -1d, 101, double.NaN, double.PositiveInfinity })
{
 Reject(() => DisplayColor.PercentToNits(value));
 Reject(() => Displays.PercentToRaw(value,0,100));
}
Reject(() => Displays.PercentToRaw(50,0,0));
Reject(() => Displays.PercentToRaw(50,100,0));
foreach (var (name,size) in new[] { ("Header",20), ("DisplayPath",72), ("DisplayMode",64), ("AdvancedInfo",36), ("WhiteLevel",24), ("SetWhiteLevel",28), ("SourceName",84), ("TargetName",420) })
{
 var type = typeof(DisplayColor).GetNestedType(name, BindingFlags.NonPublic)!;
 Equal(size, Marshal.SizeOf(type));
}
Equal(20, new ColorState("HDR",true,160,null).SdrPercent!.Value);
Console.WriteLine($"PASS: {checks} display conversion, input validation and native ABI checks; no device writes.");
