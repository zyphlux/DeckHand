using DeckHand;
using System.Buffers.Binary;

int checks=0;
void Check(bool condition,string message) { checks++; if(!condition)throw new Exception(message); }
string Id()=>Guid.NewGuid().ToString();
using var adapter=new SimulatedAdapter();
var service=new CommandService(adapter);
var command=new Command(Id(),"display.brightness.set","demo-display",62);
var replies=await Task.WhenAll(service.Handle(command),service.Handle(command));
Check(adapter.Writes==1,"Concurrent duplicate executed twice");
Check(replies[0]==replies[1],"Duplicate result differs");
Check(replies[0].State!.Devices.Displays[0].Current==62,"State not read back");
Check((await service.Handle(command with { Value=20 })).Code=="ID_CONFLICT","Reused id accepted");
Check((await service.Handle(new(Id(),"audio.volume.set",Value:101))).Code=="INVALID_ARGUMENT","Out of range accepted");
Check((await service.Handle(new(Id(),"display.brightness.set",Value:30))).Code=="INVALID_ARGUMENT","Missing resource accepted");
Check((await service.Handle(new(Id(),"shell.exec"))).Code=="NOT_SUPPORTED","Unknown command accepted");
var writesBeforeSync=adapter.Writes;
Check((await service.Handle(new(Id(),"audio.commsync.set","speakers",1))).Code=="INVALID_ARGUMENT","Unknown sync direction accepted");
Check((await service.Handle(new(Id(),"audio.commsync.set","output",2))).Code=="INVALID_ARGUMENT","Sync value other than 0/1 accepted");
Check((await service.Handle(new(Id(),"audio.commsync.set","input"))).Code=="INVALID_ARGUMENT","Sync without value accepted");
Check(adapter.Writes==writesBeforeSync,"Rejected sync command reached the adapter");
Check((await service.Handle(new(Id(),"state.get",Version:2))).Code=="VERSION_MISMATCH","Version accepted");
var before=adapter.Writes;
var snapshot=await service.Handle(new(Id(),"state.get"));
Check(adapter.Writes==before,"Reading caused a write");
Check(snapshot.State!.Sequence>replies[0].State!.Sequence,"Sequence did not increase");
Check(snapshot.State.Epoch==replies[0].State!.Epoch,"Epoch changed during session");
using(var stream=new MemoryStream())
{
 await PipeProtocol.Write(stream,command,CancellationToken.None); stream.Position=0;
 Check(await PipeProtocol.Read<Command>(stream,CancellationToken.None)==command,"Protocol round trip failed");
}
using(var stream=new MemoryStream())
{
 var header=new byte[4]; BinaryPrimitives.WriteInt32LittleEndian(header,PipeProtocol.MaximumBytes+1); stream.Write(header);stream.Position=0;
 try { await PipeProtocol.Read<Command>(stream,CancellationToken.None); throw new Exception("Oversize accepted"); } catch(InvalidDataException) { checks++; }
}
string pipe="DeckHand.Test."+Id(); using var stop=new CancellationTokenSource();
var server=PipeProtocol.Serve(pipe,service.Handle,stop.Token);
var remote=await PipeProtocol.Call(pipe,new(Id(),"display.sdrWhiteLevel.set","demo-display",25));
Check(remote.Success && remote.State!.Devices.Displays[0].Color.SdrWhiteNits==180,"Pipe command/state roundtrip failed");
stop.Cancel();await server;
string directory=Path.Combine(Path.GetTempPath(),"DeckHandTests",Id());
try
{
 var store=new ConfigurationStore(directory); var settings=new WindowSettings(Width:480,Height:800,Page:2);
 store.Save(settings);Check(store.Load()==settings,"Settings not restored");
 File.WriteAllText(Path.Combine(directory,"window.json"),"invalid");
 Check(store.Load()==new WindowSettings() && store.LoadError!=null,"Corrupt config not handled");
 try { store.Save(settings with { Width=double.NaN });throw new Exception("Invalid dimensions accepted"); }catch(InvalidDataException){checks++;}
}
finally { if(Directory.Exists(directory))Directory.Delete(directory,true); }
Console.WriteLine($"PASS: {checks} foundation checks (deduplication, validation, state, IPC, configuration). Simulated devices only.");
int m2=0;
void M2(bool value,string message){m2++;if(!value)throw new Exception(message);}
string workflows=Path.Combine(Path.GetTempPath(),"DeckHandTests",Id());
try
{
 using var simulated=new SimulatedAdapter();int launches=0;
 using var workflow=new WorkflowAdapter(simulated,workflows,_=>launches++);
 var commands=new CommandService(workflow);
 var action=new SavedAction(Id(),"测试快捷方式","https://example.com");
 M2((await commands.Handle(new(Id(),"action.save",Action:action))).Success,"Save action failed");
 M2((await workflow.Read()).Actions.Count==1,"Saved action absent");
 var scene=new SavedScene(Id(),"测试场景",[new("audio.volume.set",Value:42),new("display.brightness.set","demo-display",60),new("action.run",action.Id)]);
 M2((await commands.Handle(new(Id(),"scene.save",Scene:scene))).Success,"Save scene failed");
 var run=new Command(Id(),"scene.run",scene.Id);
 var first=await commands.Handle(run);
 M2(first.Success && first.Value==3 && launches==1,"Scene did not execute in order");
 await commands.Handle(run);
 M2(launches==1,"Scene duplicate replayed");
 using(var restored=new WorkflowAdapter(new SimulatedAdapter(),workflows,_=>{}))
 {var state=await restored.Read();M2(state.Scenes.Count==1 && state.Actions.Count==1,"Workflow persistence failed");}
 var unsafeScene=new SavedScene(Id(),"无效",[new("host.stop")]);
 M2(!(await commands.Handle(new(Id(),"scene.save",Scene:unsafeScene))).Success,"Lifecycle action accepted inside scene");
 var failing=new SavedScene(Id(),"失败",[new("audio.volume.set",Value:20),new("action.run","missing"),new("display.brightness.set","demo-display",1)]);
 await commands.Handle(new(Id(),"scene.save",Scene:failing));
 var failed=await commands.Handle(new(Id(),"scene.run",failing.Id));
 M2(!failed.Success && failed.Message.Contains("1/3"),"Partial scene progress missing");
 M2((await workflow.Read()).Displays[0].Current==60,"Scene continued after failure");
 M2((await commands.Handle(new(Id(),"audio.input.mute.set",Value:2))).Code=="INVALID_ARGUMENT","Invalid mute accepted");
 M2(Shortcuts.Parse("Ctrl+Shift+S").Length==3,"Hotkey parser failed");
 try{Shortcuts.Parse("Ctrl+Ctrl+S");throw new Exception("Duplicate modifier accepted");}catch(InvalidDataException){m2++;}
 try{Shortcuts.Parse("A+B");throw new Exception("Multiple primary keys accepted");}catch(InvalidDataException){m2++;}
}
finally{if(Directory.Exists(workflows))Directory.Delete(workflows,true);}
Console.WriteLine($"PASS: {m2} M2 workflow/mute/shortcut checks. No software launched or keys injected.");

int m3=0;
void M3(bool value,string message){m3++;if(!value)throw new Exception(message);}
string windows=Path.Combine(Path.GetTempPath(),"DeckHandTests",Id());
try
{
 var main=new ConfigurationStore(windows);
 var audio=new ConfigurationStore(windows,"page-1");
 var display=new ConfigurationStore(windows,"page-2");
 main.Save(new(Width:720,Height:650));audio.Save(new(Width:400,Height:900,Page:1));display.Save(new(Width:800,Height:400,Page:2));
 M3(main.Load().Width==720 && audio.Load().Width==400 && display.Load().Width==800,"Window layouts overwrite one another");
 M3(new ConfigurationStore(windows,"page-1").Load().Height==900,"Detached layout not restored");
 File.WriteAllText(Path.Combine(windows,"window-page-2.json"),"invalid");
 M3(display.LoadError==null && display.Load()==new WindowSettings() && display.LoadError!=null,"Detached corrupt layout not detected");
 M3(audio.Load().Page==1,"Corruption affected another window");
 try{new ConfigurationStore(windows,"../escape").Save(new());throw new Exception("Path escaped");}catch(InvalidDataException){m3++;}
}
finally{if(Directory.Exists(windows))Directory.Delete(windows,true);}
var delayed=new TaskCompletionSource<Reply>();int calls=0;
var original=snapshot.State!;
var shared=new HostClient(c=>++calls==1?delayed.Task:Task.FromResult(new Reply(c.Id,true,"OK","",original with {Sequence=100})));
int notifications=0;shared.StateChanged+=_=>notifications++;
var slow=shared.Refresh();await shared.Refresh();
delayed.SetResult(new Reply(Id(),true,"OK","",original with {Sequence=99}));await slow;
M3(shared.State!.Sequence==100,"Late reply regressed shared state");
M3(notifications==1,"Late reply notified windows with stale state");
var syncClient=new HostClient(service.Handle);int firstView=0,secondView=0;
Action<StateEnvelope> firstViewHandler=_=>firstView++;
syncClient.StateChanged+=firstViewHandler;syncClient.StateChanged+=_=>secondView++;
await syncClient.Set("display.brightness.set","demo-display",73);
M3(firstView==1 && secondView==1 && syncClient.State!.Devices.Displays[0].Current==73,"Windows did not share confirmed state");
syncClient.StateChanged-=firstViewHandler;await syncClient.Refresh();
M3(firstView==1 && secondView==2,"Closed view subscription persisted");
Console.WriteLine($"PASS: {m3} M3 configuration isolation and shared-state checks.");

int deckChecks=0;
void Deck(bool value,string message){deckChecks++;if(!value)throw new Exception(message);}
void RejectDeck(DeckProfile value){try{DeckStore.Validate(value);throw new Exception("Invalid deck accepted");}catch(InvalidDataException){deckChecks++;}}
var profile=DeckStore.CreateDefault();DeckStore.Validate(profile);
        Deck(profile.Pages.Select(p=>p.Position).SequenceEqual(new[]{-1,0,1}),"Signed page order incorrect");
using var generatedAdapter=new SimulatedAdapter();
var generatedState=await generatedAdapter.Read();
var generated=DeckStore.CreateFromDevices(generatedState);
DeckStore.Validate(generated);
Deck(generated.Pages.Any(p=>p.Widgets.Any(w=>w.Kind=="output-volume")),"Generated home missing volume");
Deck(generated.Pages.Any(p=>p.Widgets.Any(w=>w.Kind=="display-brightness" && w.Target=="demo-display")),"Generated home missing bound brightness");
var serializedDefault=System.Text.Json.JsonSerializer.Serialize(profile);
var roundtrip=System.Text.Json.JsonSerializer.Deserialize<DeckProfile>(serializedDefault)!;
DeckStore.Validate(roundtrip);
Deck(roundtrip.Pages.All(p=>p.Columns==null),"Legacy deck page columns should remain unset");
var homeForColumns=profile.Pages.Single(p=>p.Id==profile.HomePageId);
var widePage=homeForColumns with {Columns=6};
var wideProfile=profile with {Pages=profile.Pages.Select(p=>p.Id==homeForColumns.Id?widePage:p).ToList()};
var clock=homeForColumns.Widgets.Single(w=>w.Kind=="clock");
var shifted=DeckStore.UpdateWidget(wideProfile,homeForColumns.Id,clock with {X=4});
Deck(shifted.Pages.Single(p=>p.Id==homeForColumns.Id).Widgets.Single(w=>w.Id==clock.Id).X==4,"Per-page columns ignored");
RejectDeck(profile with {Pages=profile.Pages.Select(p=>p.Id==homeForColumns.Id?p with {Columns=1}:p).ToList()});
var homePage=profile.Pages.Single(p=>p.Id==profile.HomePageId);var widget=homePage.Widgets[0];
Deck(DeckStore.FindSpace(homePage,4,2,2)==(0,2),"First available space incorrect");
var moved=DeckStore.UpdateWidget(profile,homePage.Id,widget with {Y=2});
Deck(profile.Pages.Single(p=>p.Id==homePage.Id).Widgets[0].Y==0,"Editing mutated saved profile");
Deck(moved.Pages.Single(p=>p.Id==homePage.Id).Widgets.Single(w=>w.Id==widget.Id).Y==2,"Move not applied");
try{DeckStore.UpdateWidget(profile,homePage.Id,widget with {X=2});throw new Exception("Overlap accepted");}catch(InvalidDataException){deckChecks++;}
RejectDeck(profile with {Columns=2});RejectDeck(profile with {HomePageId=Id()});
RejectDeck(profile with {Pages=profile.Pages.Select(p=>p with {Position=0}).ToList()});
try{DeckStore.UpdateWidget(profile,homePage.Id,widget with {X=int.MaxValue,Width=int.MaxValue});throw new Exception("Overflow bounds accepted");}catch(InvalidDataException){deckChecks++;}
string deckDirectory=Path.Combine(Path.GetTempPath(),"DeckHandTests",Id());
try
{
 var disk=new DeckStore(deckDirectory);var custom=moved with {HomePageId=moved.Pages[0].Id};disk.Save(custom);
 var restored=new DeckStore(deckDirectory).Load();
 Deck(restored.HomePageId==custom.HomePageId && restored.Pages.Single(p=>p.Id==homePage.Id).Widgets.Single(w=>w.Id==widget.Id).Y==2,"Deck save/reload failed");
 File.WriteAllText(Path.Combine(deckDirectory,"deck.json"),"broken");var broken=new DeckStore(deckDirectory);broken.Load();
 Deck(broken.LoadError!=null,"Corrupt deck not reported");
 try{broken.Save(profile);throw new Exception("Corrupt original overwritten");}catch(InvalidDataException){deckChecks++;}
 Deck(File.ReadAllText(Path.Combine(deckDirectory,"deck.json"))=="broken","Corrupt original lost");
}
finally{if(Directory.Exists(deckDirectory))Directory.Delete(deckDirectory,true);}
Console.WriteLine($"PASS: {deckChecks} deck layout, ordering, bounds, overlap and persistence checks.");

int migrationChecks=0;
void Migrated(bool condition,string message){migrationChecks++;if(!condition)throw new Exception(message);}
string migrationRoot=Path.Combine(Path.GetTempPath(),"DeckHandTests",Id());
try
{
 string legacy=Path.Combine(migrationRoot,"DeskControl"),target=Path.Combine(migrationRoot,"DeckHand");
 Migrated(HostRuntime.MigrateLegacyData(target)==target && !Directory.Exists(target),"Created a folder without legacy data");
 Directory.CreateDirectory(legacy);File.WriteAllText(Path.Combine(legacy,"deck.json"),"{\"v\":1}");File.WriteAllText(Path.Combine(legacy,"host.log"),"log");
 HostRuntime.MigrateLegacyData(target);
 Migrated(File.ReadAllText(Path.Combine(target,"deck.json"))=="{\"v\":1}","Settings not copied");
 Migrated(!File.Exists(Path.Combine(target,"host.log")),"Log copied");
 Migrated(File.Exists(Path.Combine(legacy,"deck.json")),"Legacy settings removed");
 File.WriteAllText(Path.Combine(target,"deck.json"),"{\"v\":2}");HostRuntime.MigrateLegacyData(target);
 Migrated(File.ReadAllText(Path.Combine(target,"deck.json"))=="{\"v\":2}","Existing settings overwritten");
 Migrated(Directory.GetDirectories(migrationRoot).Length==2,"Staging folder left behind");
}
finally{if(Directory.Exists(migrationRoot))Directory.Delete(migrationRoot,true);}
Console.WriteLine($"PASS: {migrationChecks} legacy Desk Control settings migration checks.");
