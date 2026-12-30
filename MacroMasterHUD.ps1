if([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT){throw 'Macro Master HUD requires Windows with WPF.'}
if($PSVersionTable.PSVersion.Major -lt 5){throw 'Macro Master HUD requires Windows PowerShell 5.1 or later.'}
if([Threading.Thread]::CurrentThread.GetApartmentState() -ne [Threading.ApartmentState]::STA){throw 'WPF requires an STA thread. Start the app with the included Run Macro Master HUD.cmd file.'}
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase -ErrorAction Stop
$instanceCreated=$false
$script:appMutex=[System.Threading.Mutex]::new($true,'Local\MacroMasterHUD-v1',[ref]$instanceCreated)
if(-not $instanceCreated){[void][Windows.MessageBox]::Show('Macro Master HUD is already running in this Windows session. Use the existing window or close it first.','Macro Master HUD',[Windows.MessageBoxButton]::OK,[Windows.MessageBoxImage]::Information);$script:appMutex.Dispose();exit 0}

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class MacroMasterInput {
    public static uint LastSendInputCount=0;
    public static int LastSendInputError=0;
    private delegate IntPtr HookProc(int code, IntPtr wParam, IntPtr lParam);
    private static HookProc _keyboardCallback, _mouseCallback;
    private static IntPtr _keyboardHook=IntPtr.Zero, _mouseHook=IntPtr.Zero, _target=IntPtr.Zero;
    private static int _lastMoveTick=0;
    public static bool CaptureMouseMovement=false;
    [StructLayout(LayoutKind.Sequential)] private struct KeyboardData { public uint vkCode, scanCode, flags, time; public UIntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] private struct MouseData { public int x, y; public uint mouseData, flags, time; public UIntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] private struct MouseInputData { public int dx, dy; public uint mouseData, flags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] private struct KeyInputData { public ushort vk, scan; public uint flags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Explicit)] private struct InputUnion { [FieldOffset(0)] public MouseInputData mouse; [FieldOffset(0)] public KeyInputData keyboard; }
    [StructLayout(LayoutKind.Sequential)] private struct InputData { public uint type; public InputUnion data; }
    [DllImport("user32.dll", SetLastError=true)] private static extern IntPtr SetWindowsHookEx(int id, HookProc callback, IntPtr module, uint threadId);
    [DllImport("user32.dll", SetLastError=true)] private static extern bool UnhookWindowsHookEx(IntPtr hook);
    [DllImport("user32.dll")] private static extern IntPtr CallNextHookEx(IntPtr hook, int code, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr hwnd, uint message, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] private static extern short GetAsyncKeyState(int key);
    [StructLayout(LayoutKind.Sequential)] private struct PointData { public int x, y; }
    [DllImport("user32.dll")] private static extern bool GetCursorPos(out PointData point);
    public static bool IsKeyDown(int key) { return (GetAsyncKeyState(key)&0x8000)!=0; }
    public static bool IsExternalForeground(IntPtr hwnd) { return GetForegroundWindow()!=hwnd; }
    public static bool GetCursorPosition(out int x,out int y) { PointData p;bool ok=GetCursorPos(out p);x=p.x;y=p.y;return ok; }
    [DllImport("user32.dll", SetLastError=true)] public static extern bool SetCursorPos(int x, int y);
    public static bool StartVisualHooks(IntPtr hwnd) {
        _target=hwnd; _keyboardCallback=KeyboardCallback; _mouseCallback=MouseCallback;
        // Low-level hooks execute on the installing thread; keep them in this process.
        _keyboardHook=SetWindowsHookEx(13,_keyboardCallback,IntPtr.Zero,0);
        _mouseHook=SetWindowsHookEx(14,_mouseCallback,IntPtr.Zero,0);
        if(_keyboardHook==IntPtr.Zero || _mouseHook==IntPtr.Zero){StopVisualHooks();return false;}
        return true;
    }
    public static void StopVisualHooks() {
        if(_keyboardHook!=IntPtr.Zero){UnhookWindowsHookEx(_keyboardHook);_keyboardHook=IntPtr.Zero;}
        if(_mouseHook!=IntPtr.Zero){UnhookWindowsHookEx(_mouseHook);_mouseHook=IntPtr.Zero;}
        _target=IntPtr.Zero;
    }
    private static IntPtr KeyboardCallback(int code, IntPtr message, IntPtr data) {
        if(code>=0 && _target!=IntPtr.Zero){int m=message.ToInt32();if(m==0x100 || m==0x104 || m==0x101 || m==0x105){KeyboardData d=(KeyboardData)Marshal.PtrToStructure(data,typeof(KeyboardData));if((d.flags&0x10)==0)PostMessage(_target,0x8001,new IntPtr((int)d.vkCode),new IntPtr((m==0x100 || m==0x104)?1:0));}}
        return CallNextHookEx(_keyboardHook,code,message,data);
    }
    private static IntPtr MouseCallback(int code, IntPtr message, IntPtr data) {
        if(code>=0 && message.ToInt32()==0x200 && !CaptureMouseMovement) return CallNextHookEx(_mouseHook,code,message,data);
        if(code>=0 && _target!=IntPtr.Zero && GetForegroundWindow()!=_target){int m=message.ToInt32(),button=0,down=0;MouseData d=(MouseData)Marshal.PtrToStructure(data,typeof(MouseData));
            if(m==0x200 && CaptureMouseMovement){int tick=Environment.TickCount;if(unchecked(tick-_lastMoveTick)>=30){_lastMoveTick=tick;PostMessage(_target,0x8003,new IntPtr(d.x),new IntPtr(d.y));}}
            if(m==0x201){button=1;down=1;}else if(m==0x202){button=1;}else if(m==0x204){button=2;down=1;}else if(m==0x205){button=2;}else if(m==0x207){button=3;down=1;}else if(m==0x208){button=3;}else if(m==0x20B || m==0x20C){int x=(int)((d.mouseData>>16)&0xffff);button=x==1?4:5;down=m==0x20B?1:0;}else if(m==0x20A){button=6;down=1;}
            if(button!=0){IntPtr value=button==6?new IntPtr((int)(short)(d.mouseData>>16)):new IntPtr(down);PostMessage(_target,0x8002,new IntPtr(button),value);}}
        return CallNextHookEx(_mouseHook,code,message,data);
    }
    [DllImport("user32.dll", SetLastError=true)] private static extern uint SendInput(uint count, InputData[] inputs, int size);
    [DllImport("user32.dll", SetLastError=true)] public static extern bool RegisterHotKey(IntPtr hwnd, int id, uint modifiers, uint vk);
    [DllImport("user32.dll", SetLastError=true)] public static extern bool UnregisterHotKey(IntPtr hwnd, int id);
    private const uint KEYUP=0x0002, LEFTDOWN=0x0002, LEFTUP=0x0004, RIGHTDOWN=0x0008, RIGHTUP=0x0010, MIDDLEDOWN=0x0020, MIDDLEUP=0x0040, XDOWN=0x0080, XUP=0x0100, WHEEL=0x0800;
    private static void SendKey(int vk,uint flags) { InputData[] a=new InputData[1];a[0].type=1;a[0].data.keyboard.vk=(ushort)vk;a[0].data.keyboard.flags=flags;LastSendInputCount=SendInput(1,a,Marshal.SizeOf(typeof(InputData)));LastSendInputError=Marshal.GetLastWin32Error(); }
    private static void SendMouse(uint flags,uint data) { InputData[] a=new InputData[1];a[0].type=0;a[0].data.mouse.mouseData=data;a[0].data.mouse.flags=flags;LastSendInputCount=SendInput(1,a,Marshal.SizeOf(typeof(InputData)));LastSendInputError=Marshal.GetLastWin32Error(); }
    public static void KeyDown(int vk) { SendKey(vk,0); }
    public static void KeyUp(int vk) { SendKey(vk,KEYUP); }
    public static void MouseDown(int button) { switch(button){case 1:SendMouse(LEFTDOWN,0);break;case 2:SendMouse(RIGHTDOWN,0);break;case 3:SendMouse(MIDDLEDOWN,0);break;case 4:SendMouse(XDOWN,1);break;case 5:SendMouse(XDOWN,2);break;} }
    public static void MouseUp(int button) { switch(button){case 1:SendMouse(LEFTUP,0);break;case 2:SendMouse(RIGHTUP,0);break;case 3:SendMouse(MIDDLEUP,0);break;case 4:SendMouse(XUP,1);break;case 5:SendMouse(XUP,2);break;} }
    public static void Wheel(int delta) { SendMouse(WHEEL,unchecked((uint)delta)); }
}
'@
[xml]$xaml = @'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml" Title="Macro Master HUD v1.0" Width="1360" Height="950" MinWidth="1100" MinHeight="760" WindowStartupLocation="CenterScreen" Background="#07111F" Foreground="#EDF4FF" FontFamily="Segoe UI">
 <Window.Resources>
  <SolidColorBrush x:Key="Card" Color="#111C2B"/><SolidColorBrush x:Key="Edge" Color="#314258"/><SolidColorBrush x:Key="Muted" Color="#9AABC1"/>
  <Style TargetType="Button"><Setter Property="Foreground" Value="#EDF4FF"/><Setter Property="Background" Value="#263448"/><Setter Property="BorderBrush" Value="#465A73"/><Setter Property="BorderThickness" Value="1"/><Setter Property="Padding" Value="12,7"/><Setter Property="Margin" Value="4"/><Setter Property="FontSize" Value="13"/><Setter Property="Cursor" Value="Hand"/></Style>
  <Style TargetType="CheckBox"><Setter Property="Foreground" Value="#DCE7F5"/><Setter Property="Margin" Value="5,5"/><Setter Property="FontSize" Value="13"/></Style>
  <Style TargetType="TextBox"><Setter Property="Foreground" Value="#EDF4FF"/><Setter Property="Background" Value="#202F42"/><Setter Property="BorderBrush" Value="#465A73"/><Setter Property="Padding" Value="8,5"/><Setter Property="Margin" Value="4"/></Style>
  <Style TargetType="Slider"><Setter Property="Margin" Value="8,0"/><Setter Property="VerticalAlignment" Value="Center"/></Style>
  <Style x:Key="CardBorder" TargetType="Border"><Setter Property="Background" Value="{DynamicResource Card}"/><Setter Property="BorderBrush" Value="{DynamicResource Edge}"/><Setter Property="BorderThickness" Value="1"/><Setter Property="CornerRadius" Value="10"/><Setter Property="Padding" Value="14"/><Setter Property="Margin" Value="0,4,0,10"/></Style>
  <Style x:Key="Section" TargetType="TextBlock"><Setter Property="FontSize" Value="14"/><Setter Property="FontWeight" Value="SemiBold"/><Setter Property="Foreground" Value="#DDE9F8"/><Setter Property="Margin" Value="2,9,0,7"/></Style>
  <Style x:Key="Subhead" TargetType="TextBlock"><Setter Property="FontSize" Value="13"/><Setter Property="FontWeight" Value="SemiBold"/><Setter Property="Foreground" Value="#EAF2FD"/><Setter Property="Margin" Value="0,0,0,10"/></Style>
  <Style x:Key="KeyButton" TargetType="Button" BasedOn="{StaticResource {x:Type Button}}"><Setter Property="Background" Value="#E8EEF6"/><Setter Property="Foreground" Value="#142033"/><Setter Property="BorderBrush" Value="#8998AA"/><Setter Property="BorderThickness" Value="1"/><Setter Property="Padding" Value="3,2"/><Setter Property="Margin" Value="2"/><Setter Property="MinWidth" Value="34"/><Setter Property="MinHeight" Value="27"/><Setter Property="FontSize" Value="11"/><Setter Property="Template"><Setter.Value><ControlTemplate TargetType="Button"><Border x:Name="KeyFace" Background="{TemplateBinding Background}" BorderBrush="{TemplateBinding BorderBrush}" BorderThickness="{TemplateBinding BorderThickness}" CornerRadius="4"><ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center" Margin="{TemplateBinding Padding}" TextElement.Foreground="{TemplateBinding Foreground}"/></Border><ControlTemplate.Triggers><Trigger Property="IsMouseOver" Value="True"><Setter TargetName="KeyFace" Property="BorderBrush" Value="#329AFF"/></Trigger><Trigger Property="IsPressed" Value="True"><Setter TargetName="KeyFace" Property="Background" Value="#D5E3F4"/><Setter TargetName="KeyFace" Property="BorderBrush" Value="#329AFF"/></Trigger><Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="KeyFace" Property="BorderBrush" Value="#329AFF"/></Trigger><Trigger Property="IsEnabled" Value="False"><Setter TargetName="KeyFace" Property="Opacity" Value="0.65"/></Trigger></ControlTemplate.Triggers></ControlTemplate></Setter.Value></Setter></Style>
 </Window.Resources>
 <DockPanel>
  <Border x:Name="TitleBar" DockPanel.Dock="Top" Background="#1A293B" Padding="16,9" BorderBrush="#3A4D63" BorderThickness="0,0,0,1">
   <Grid><Grid.ColumnDefinitions><ColumnDefinition Width="Auto"/><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/><ColumnDefinition Width="Auto"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions>
    <StackPanel Orientation="Horizontal"><TextBlock Text="⚙" FontSize="22" Margin="0,0,12,0"/><StackPanel><TextBlock Text="Macro Master HUD v1.0" FontSize="17" FontWeight="SemiBold"/><TextBlock Text="made by Lord_DraculaX" FontSize="11" Foreground="#9AABC1"/></StackPanel><Border x:Name="ReadyBadgeBorder" Background="#103C2E" BorderBrush="#1D9661" BorderThickness="1" CornerRadius="14" Padding="10,4" Margin="16,4,0,4"><TextBlock x:Name="ReadyBadge" Text="● READY" Foreground="#70EFAE" FontSize="12"/></Border></StackPanel>
    <StackPanel Grid.Column="1" Orientation="Horizontal" HorizontalAlignment="Center"><Button x:Name="MacroTab" Content="●  MACRO RECORDER" Background="#153E62" BorderBrush="#318CE5"/><Button x:Name="ClickTab" Content="⚡  AUTO CLICKER"/></StackPanel>
    <Button x:Name="ResetBtn" Grid.Column="2" Content="↺ RESET" ToolTip="Reset settings to defaults; keep saved macro history"/><Button x:Name="ThemeBtn" Grid.Column="3" Content="THEME:  ☀ Light  |  ☾ Dark" Background="Transparent" BorderBrush="Transparent" Foreground="#C4D3E5"/><StackPanel Grid.Column="4" Orientation="Horizontal"><Button x:Name="MinBtn" Content="—" Width="38"/><Button x:Name="CloseBtn" Content="×" Width="38" Background="#5B2732" BorderBrush="#A44452"/></StackPanel>
   </Grid>
  </Border>
  <ScrollViewer VerticalScrollBarVisibility="Auto" HorizontalScrollBarVisibility="Disabled" Padding="18,10">
   <Grid>
    <StackPanel x:Name="MacroView">
     <TextBlock Text="SECTION 1 · STATUS &amp; TIMER" Style="{StaticResource Section}"/>
     <Border Style="{StaticResource CardBorder}"><Grid><Grid.ColumnDefinitions><ColumnDefinition Width="70"/><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions><Grid Width="54" Height="54"><Ellipse Width="54" Height="54" Stroke="#34475B" StrokeThickness="7"/><Path x:Name="TimerProgressPath" Width="54" Height="54" Stroke="#329AFF" StrokeThickness="7" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Fill="Transparent" IsHitTestVisible="False"/></Grid><StackPanel Grid.Column="1" VerticalAlignment="Center"><StackPanel Orientation="Horizontal"><TextBlock x:Name="MacroTimer" Text="00:00:00" FontFamily="Consolas" FontSize="29" FontWeight="SemiBold"/><TextBlock x:Name="MacroDuration" Text="  /  01:00:00" Foreground="#9AABC1" FontSize="19" VerticalAlignment="Center"/><Button x:Name="TimerResetBtn" Content="↺ RESET" Padding="8,4" ToolTip="Reset elapsed timer"/></StackPanel><TextBlock x:Name="MacroStatus" Text="●  IDLE / READY" Foreground="#52D896" FontSize="12"/></StackPanel><StackPanel Grid.Column="2" Orientation="Horizontal" VerticalAlignment="Center"><Button x:Name="NoLimitBtn" Content="No Limit" Tag="0" ToolTip="Run without a duration limit"/><Border x:Name="ManualDurationGroup" Background="#202F42" BorderBrush="#465A73" BorderThickness="1" CornerRadius="6" Margin="4" Padding="6,3"><StackPanel Orientation="Horizontal" VerticalAlignment="Center"><StackPanel><TextBlock Text="H" FontSize="9" HorizontalAlignment="Center" Foreground="#9AABC1"/><TextBox x:Name="MacroHours" Text="01" Width="32" Margin="0" Padding="2,3" BorderThickness="0" Background="Transparent" Tag="timer-segment" ToolTip="Hours"/></StackPanel><TextBlock Text=":" Margin="2,9,2,0" Foreground="#9AABC1" VerticalAlignment="Center"/><StackPanel><TextBlock Text="M" FontSize="9" HorizontalAlignment="Center" Foreground="#9AABC1"/><TextBox x:Name="MacroMinutes" Text="00" Width="32" Margin="0" Padding="2,3" BorderThickness="0" Background="Transparent" Tag="timer-segment" ToolTip="Minutes"/></StackPanel><TextBlock Text=":" Margin="2,9,2,0" Foreground="#9AABC1" VerticalAlignment="Center"/><StackPanel><TextBlock Text="S" FontSize="9" HorizontalAlignment="Center" Foreground="#9AABC1"/><TextBox x:Name="MacroSeconds" Text="00" Width="32" Margin="0" Padding="2,3" BorderThickness="0" Background="Transparent" Tag="timer-segment" ToolTip="Seconds"/></StackPanel></StackPanel></Border><Button x:Name="ManualBtn" Content="Set" ToolTip="Set custom duration"/></StackPanel></Grid></Border>
     <TextBlock Text="SECTION 2 · CONTROL BUTTONS" Style="{StaticResource Section}"/>
     <UniformGrid Columns="4" Margin="-4,0, -4,8"><Button x:Name="RecordBtn" Content="●  RECORD&#x0a;F6" Height="62" Background="#552431" BorderBrush="#B24858" FontWeight="SemiBold"/><Button x:Name="PlayBtn" Content="▶  PLAY / STOP&#x0a;F8" Height="62" Background="#087342" BorderBrush="#26C97B" FontWeight="SemiBold"/><Button x:Name="PauseBtn" Content="Ⅱ  PAUSE&#x0a;F9" Height="62" Background="#405064" BorderBrush="#708198" FontWeight="SemiBold"/><Button x:Name="ForceBtn" Content="■  FORCE STOP (ESC)&#x0a;Esc" Height="62" Background="#C83445" BorderBrush="#FF6572" FontWeight="SemiBold"/></UniformGrid>
     <TextBlock Text="SECTION 3 · CONFIGURATION &amp; HOTKEYS" Style="{StaticResource Section}"/>
     <Grid><Grid.ColumnDefinitions><ColumnDefinition Width="*"/><ColumnDefinition Width="*"/></Grid.ColumnDefinitions>
      <Border Style="{StaticResource CardBorder}" Margin="0,4,6,10"><StackPanel><TextBlock Text="SETTINGS &amp; CONFIGURATION" Style="{StaticResource Subhead}"/><StackPanel Orientation="Horizontal" VerticalAlignment="Center"><RadioButton x:Name="LoopInf" Content="Loop Infinite" IsChecked="True" GroupName="Loop" Foreground="#DCE7F5" Margin="5"/><RadioButton x:Name="LoopCount" Content="Loop Count" GroupName="Loop" Foreground="#DCE7F5" Margin="5"/><TextBox x:Name="LoopCountBox" Text="1" Width="42" MaxLength="5" ToolTip="Number of total playback passes"/></StackPanel><DockPanel Margin="0,9"><TextBlock Text="Speed:" VerticalAlignment="Center"/><Slider x:Name="SpeedSlider" Minimum="0.2" Maximum="3" Value="1" Width="190"/><TextBlock x:Name="SpeedText" Text="1.0x (Normal)" VerticalAlignment="Center"/></DockPanel><CheckBox x:Name="RecordMouseMovement" Content="Record Mouse Movement" IsChecked="True"/><CheckBox x:Name="RecordClicksScrolls" Content="Record Clicks &amp; Scrolls" IsChecked="True"/><CheckBox x:Name="RecordKeyboard" Content="Record Keyboard" IsChecked="True"/></StackPanel></Border>
      <Border Grid.Column="1" Style="{StaticResource CardBorder}" Margin="6,4,0,10"><StackPanel><TextBlock Text="CUSTOM HOTKEYS" Style="{StaticResource Subhead}"/><Grid><Grid.ColumnDefinitions><ColumnDefinition Width="105"/><ColumnDefinition Width="*"/></Grid.ColumnDefinitions><Grid.RowDefinitions><RowDefinition/><RowDefinition/><RowDefinition/></Grid.RowDefinitions><TextBlock Text="Record Key:" VerticalAlignment="Center"/><TextBox x:Name="RecordKey" Grid.Column="1" Text="F6"/><TextBlock Grid.Row="1" Text="Playback Key:" VerticalAlignment="Center"/><TextBox x:Name="PlaybackKey" Grid.Row="1" Grid.Column="1" Text="F8"/><TextBlock Grid.Row="2" Text="Stop / Abort Key:" VerticalAlignment="Center"/><TextBox x:Name="AbortKey" Grid.Row="2" Grid.Column="1" Text="ESC"/></Grid><TextBlock Text="Minimize to keep it running: Playback Key starts/stops playback; Stop / Abort Key stops it." Foreground="#9AABC1" FontSize="11" TextWrapping="Wrap" Margin="4"/></StackPanel></Border>
     </Grid>
     <DockPanel><TextBlock Text="SAVED HISTORY / MACROS" Style="{StaticResource Section}"/><Button x:Name="SaveBtn" DockPanel.Dock="Right" Content="＋  Save Current" Background="#1D5D9B" BorderBrush="#328BD6"/></DockPanel>
     <Border Style="{StaticResource CardBorder}" Padding="8"><StackPanel x:Name="HistoryList"><TextBlock x:Name="HistoryEmpty" Text="No saved macros yet. Use Save Current to add one." Foreground="#9AABC1" FontSize="12" Margin="6"/></StackPanel></Border>
     <TextBlock Text="VIRTUAL KEYBOARD &amp; MOUSE INTERACTION" Style="{StaticResource Section}"/><TextBlock Text="Hardware input visualizer &amp; click-trigger overlay" Foreground="#9AABC1" FontSize="11" Margin="2,0,0,7"/>
     <Grid><Grid.ColumnDefinitions><ColumnDefinition Width="3.3*"/><ColumnDefinition Width="1*"/></Grid.ColumnDefinitions><Border Style="{StaticResource CardBorder}" Margin="0,4,6,10"><StackPanel><DockPanel Margin="2,0,2,6"><Border x:Name="RecordBadgeBorder" Background="#163A2D" BorderBrush="#2AA56A" BorderThickness="1" CornerRadius="5" Padding="7,3" Margin="2"><TextBlock x:Name="RecordBadge" Text="RECORD: F6" Foreground="#66E7A2" FontSize="10"/></Border><Border x:Name="PlaybackBadgeBorder" Background="#163A2D" BorderBrush="#2AA56A" BorderThickness="1" CornerRadius="5" Padding="7,3" Margin="2"><TextBlock x:Name="PlaybackBadge" Text="PLAY: F8" Foreground="#66E7A2" FontSize="10"/></Border><Border x:Name="AbortBadgeBorder" Background="#48212A" BorderBrush="#B94858" BorderThickness="1" CornerRadius="5" Padding="7,3" Margin="2"><TextBlock x:Name="AbortBadge" Text="ESC · ABORT" Foreground="#FF7F8A" FontSize="10"/></Border></DockPanel><StackPanel x:Name="KeyPanel"/><TextBlock Text="Keys return to white when released; assigned shortcuts stay highlighted." Foreground="#9AABC1" FontSize="10" Margin="4,5,0,0"/></StackPanel></Border><Border Grid.Column="1" Style="{StaticResource CardBorder}" Margin="6,4,0,10"><StackPanel HorizontalAlignment="Center"><Grid Width="178" Height="194"><Border x:Name="MouseBody" Width="112" Height="168" HorizontalAlignment="Center" VerticalAlignment="Top" CornerRadius="45,45,35,35" Background="#202C3B" BorderBrush="#788AA1" BorderThickness="2"><Grid><Grid.RowDefinitions><RowDefinition Height="58"/><RowDefinition Height="34"/><RowDefinition Height="*"/></Grid.RowDefinitions><Grid.ColumnDefinitions><ColumnDefinition/><ColumnDefinition/></Grid.ColumnDefinitions><Border x:Name="MouseLeftVisual" Grid.Column="0" BorderBrush="#71839A" BorderThickness="0,0,1,1" CornerRadius="42,0,0,0"/><Border x:Name="MouseRightVisual" Grid.Column="1" BorderBrush="#71839A" BorderThickness="0,0,0,1" CornerRadius="0,42,0,0"/><TextBlock Text="LEFT" HorizontalAlignment="Center" VerticalAlignment="Center" FontSize="10"/><TextBlock Grid.Column="1" Text="RIGHT" HorizontalAlignment="Center" VerticalAlignment="Center" FontSize="10"/><Border x:Name="MouseScrollTrack" Grid.Row="1" Grid.ColumnSpan="2" Width="16" Height="29" HorizontalAlignment="Center" Background="#0B1420" BorderBrush="#8294AB" BorderThickness="1" CornerRadius="8"><TextBlock Text="≋" Foreground="#A9B9CB" HorizontalAlignment="Center" VerticalAlignment="Center"/></Border><TextBlock Grid.Row="2" Grid.ColumnSpan="2" Text="SCROLL" Foreground="#A9B9CB" HorizontalAlignment="Center" VerticalAlignment="Center" FontSize="9"/></Grid></Border><Border x:Name="MouseSide4" Width="31" Height="12" HorizontalAlignment="Left" VerticalAlignment="Center" Margin="0,0,0,10" Background="#34465C" BorderBrush="#8798AE" BorderThickness="1" CornerRadius="4"/><Border x:Name="MouseSide5" Width="31" Height="12" HorizontalAlignment="Left" VerticalAlignment="Center" Margin="0,26,0,0" Background="#34465C" BorderBrush="#8798AE" BorderThickness="1" CornerRadius="4"/></Grid><TextBlock Text="SIDE BUTTONS · M4 / M5" Foreground="#A9B9CB" FontSize="9" HorizontalAlignment="Center"/></StackPanel></Border></Grid>
    </StackPanel>
    <StackPanel x:Name="ClickView" Visibility="Collapsed">
     <TextBlock Text="SECTION 1 · STATUS &amp; ACTION" Style="{StaticResource Section}"/><Border Style="{StaticResource CardBorder}"><Grid><Grid.ColumnDefinitions><ColumnDefinition Width="210"/><ColumnDefinition Width="220"/><ColumnDefinition Width="220"/><ColumnDefinition Width="*"/></Grid.ColumnDefinitions><StackPanel VerticalAlignment="Center"><TextBlock Text="AUTO CLICKER" Foreground="#9AABC1"/><TextBlock x:Name="ClickStatus" Text="READY" FontSize="25" FontWeight="SemiBold"/><TextBlock x:Name="ClickIdle" Text="●  IDLE / READY" Foreground="#52D896" FontSize="12"/></StackPanel><Button x:Name="StartClickBtn" Grid.Column="1" Content="▶  START&#x0a;F6" Height="62" Background="#087342" BorderBrush="#26C97B" FontWeight="SemiBold"/><Button x:Name="StopClickBtn" Grid.Column="2" Content="■  STOP&#x0a;ESC" Height="62" Background="#A92C3E" BorderBrush="#ED5263" FontWeight="SemiBold"/><StackPanel Grid.Column="3" VerticalAlignment="Center"><TextBlock x:Name="StartHint" Text="Press F6 to start clicking"/><TextBlock x:Name="StopHint" Text="Press ESC to stop · move pointer to target after Start" Foreground="#9AABC1"/></StackPanel></Grid></Border>
     <TextBlock Text="SECTION 2 · CLICK SPEED" Style="{StaticResource Section}"/><Border Style="{StaticResource CardBorder}"><Grid><Grid.ColumnDefinitions><ColumnDefinition Width="Auto"/><ColumnDefinition Width="Auto"/><ColumnDefinition Width="Auto"/><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions><Grid.RowDefinitions><RowDefinition/><RowDefinition/></Grid.RowDefinitions><StackPanel><TextBlock Text="CLICKS PER SECOND" Style="{StaticResource Subhead}"/><StackPanel Orientation="Horizontal"><TextBox x:Name="CpsBox" Text="10" Width="65"/><TextBlock Text="CPS" VerticalAlignment="Center"/></StackPanel></StackPanel><StackPanel Grid.Column="1" Orientation="Horizontal" VerticalAlignment="Bottom" Margin="12,0"><Button x:Name="CpsDown" Content="−"/><Button x:Name="CpsUp" Content="+"/></StackPanel><Slider x:Name="CpsSlider" Grid.Column="3" Minimum="1" Maximum="100" Value="10"/><CheckBox x:Name="TurboCheck" Grid.Column="4" Content="UNLIMITED / TURBO CPS" VerticalAlignment="Center"/><TextBlock x:Name="IntervalText" Grid.Row="1" Grid.ColumnSpan="5" Text="Interval: 100 ms" Foreground="#9AABC1" FontSize="11" Margin="4,8"/></Grid></Border>
     <TextBlock Text="SECTION 3 · DURATION TIMER" Style="{StaticResource Section}"/><Border Style="{StaticResource CardBorder}"><Grid><Grid.ColumnDefinitions><ColumnDefinition Width="Auto"/><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/><ColumnDefinition Width="Auto"/><ColumnDefinition Width="Auto"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions><RadioButton x:Name="UnlimitedRadio" Content="UNLIMITED" IsChecked="True" Foreground="#DCE7F5" VerticalAlignment="Center"/><TextBlock Grid.Column="1" Text="Click until stopped" Foreground="#9AABC1" VerticalAlignment="Center"/><RadioButton x:Name="TimerRadio" Grid.Column="2" Content="SET TIMER" Foreground="#DCE7F5" VerticalAlignment="Center" Margin="8"/><TextBox x:Name="HoursBox" Grid.Column="3" Text="00" Width="50"/><TextBox x:Name="MinutesBox" Grid.Column="4" Text="10" Width="50"/><TextBox x:Name="SecondsBox" Grid.Column="5" Text="00" Width="50"/></Grid></Border>
     <TextBlock Text="SECTION 4 · CUSTOM HOTKEYS &amp; CLICK ORDER" Style="{StaticResource Section}"/><Grid><Grid.ColumnDefinitions><ColumnDefinition Width="*"/><ColumnDefinition Width="*"/></Grid.ColumnDefinitions><Border Style="{StaticResource CardBorder}" Margin="0,4,6,10"><StackPanel><TextBlock Text="CUSTOM HOTKEYS" Style="{StaticResource Subhead}"/><DockPanel><TextBlock Text="Start Key" Width="100" VerticalAlignment="Center"/><TextBox x:Name="StartKeyBox" Text="F6"/></DockPanel><DockPanel><TextBlock Text="Stop Key" Width="100" VerticalAlignment="Center"/><TextBox x:Name="StopKeyBox" Text="ESC"/></DockPanel></StackPanel></Border><Border Grid.Column="1" Style="{StaticResource CardBorder}" Margin="6,4,0,10"><StackPanel><TextBlock Text="CLICK ORDER" Style="{StaticResource Subhead}"/><StackPanel Orientation="Horizontal"><RadioButton x:Name="SimRadio" Content="Simultaneous" IsChecked="True" GroupName="Order" Foreground="#DCE7F5" Margin="5"/><RadioButton x:Name="SeqRadio" Content="In Sequence (1 → 2 → 3)" GroupName="Order" Foreground="#DCE7F5" Margin="5"/></StackPanel><TextBlock Text="Targets toggle in this panel; switching them does not open another panel." Foreground="#9AABC1" FontSize="11" Margin="4,10"/></StackPanel></Border></Grid>
     <TextBlock Text="SECTION 5 · MULTI-KEY / MOUSE SPAM" Style="{StaticResource Section}"/><TextBlock x:Name="SelectedSummary" Text="Selected: none" Foreground="#9AABC1" FontSize="12" Margin="2,0,0,6"/><Grid><Grid.ColumnDefinitions><ColumnDefinition Width="3*"/><ColumnDefinition Width="1*"/></Grid.ColumnDefinitions><Border Style="{StaticResource CardBorder}" Margin="0,4,6,10"><StackPanel x:Name="SpamKeys"/></Border><Border Grid.Column="1" Style="{StaticResource CardBorder}" Margin="6,4,0,10"><StackPanel><TextBlock Text="MOUSE BUTTONS" Style="{StaticResource Subhead}"/><Button x:Name="LeftMouse" Content="LEFT CLICK"/><Button x:Name="RightMouse" Content="RIGHT CLICK"/><Button x:Name="MiddleMouse" Content="MIDDLE CLICK"/><Button x:Name="WheelMouse" Content="SCROLL UP"/><Button x:Name="Side4Mouse" Content="M4 SIDE BUTTON"/><Button x:Name="Side5Mouse" Content="M5 SIDE BUTTON"/></StackPanel></Border></Grid>
    </StackPanel>
   </Grid>
  </ScrollViewer>
 </DockPanel>
</Window>
'@

$xaml.SelectNodes('//*[@Click]') | ForEach-Object { $_.RemoveAttribute('Click') }
$reader = New-Object System.Xml.XmlNodeReader $xaml
$window = [Windows.Markup.XamlReader]::Load($reader)
function ConvertTo-Brush([string]$color) { $converter=New-Object Windows.Media.BrushConverter; return $converter.ConvertFromString($color) }
$names = @('TitleBar','ReadyBadgeBorder','ReadyBadge','MacroTab','ClickTab','ResetBtn','ThemeBtn','MinBtn','CloseBtn','MacroView','ClickView','MacroTimer','MacroDuration','TimerResetBtn','TimerProgressPath','MacroStatus','ManualDurationGroup','MacroHours','MacroMinutes','MacroSeconds','LoopInf','LoopCount','LoopCountBox','RecordMouseMovement','RecordClicksScrolls','RecordKeyboard','RecordBtn','PlayBtn','PauseBtn','ForceBtn','NoLimitBtn','ManualBtn','SaveBtn','SpeedSlider','SpeedText','HistoryList','HistoryEmpty','KeyPanel','RecordBadgeBorder','PlaybackBadgeBorder','AbortBadgeBorder','RecordBadge','PlaybackBadge','AbortBadge','MouseBody','MouseLeftVisual','MouseRightVisual','MouseScrollTrack','MouseSide4','MouseSide5','ClickStatus','ClickIdle','StartHint','StopHint','CpsBox','CpsDown','CpsUp','CpsSlider','TurboCheck','IntervalText','UnlimitedRadio','TimerRadio','HoursBox','MinutesBox','SecondsBox','StartClickBtn','StopClickBtn','SimRadio','SeqRadio','SelectedSummary','SpamKeys','LeftMouse','RightMouse','MiddleMouse','WheelMouse','Side4Mouse','Side5Mouse','StartKeyBox','StopKeyBox','RecordKey','PlaybackKey','AbortKey')
foreach ($n in $names) { Set-Variable -Name $n -Value $window.FindName($n) -Scope Script }
$script:settingsPath=Join-Path (Join-Path $env:APPDATA 'MacroMasterHUD') 'settings.json';$script:diagnosticPath=Join-Path (Split-Path $script:settingsPath -Parent) 'diagnostics.log';$script:themeChoice='Dark';$script:durationPreference=3600
function Write-AppDiagnostic([string]$message) {
 try{$line='{0:yyyy-MM-dd HH:mm:ss.fff} {1}' -f [DateTime]::Now,$message;Add-Content -LiteralPath $script:diagnosticPath -Value $line -Encoding UTF8}
 catch{[Diagnostics.Trace]::WriteLine(('MacroMasterHUD diagnostic write failed: {0}' -f $_.Exception.Message))}
}
function Write-JsonAtomically($data,[string]$path) {
 if([string]::IsNullOrWhiteSpace($path)){throw 'A destination path is required.'}
 $directory=Split-Path -Parent $path;if([string]::IsNullOrWhiteSpace($directory)){throw 'The destination directory is invalid.'}
 if(!(Test-Path -LiteralPath $directory)){New-Item -ItemType Directory -Path $directory -Force|Out-Null}
 $tempPath='{0}.{1}.{2}.tmp' -f $path,$PID,[Guid]::NewGuid().ToString('N')
 try{$json=ConvertTo-Json -InputObject $data -Depth 12;$encoding=New-Object System.Text.UTF8Encoding($true);[IO.File]::WriteAllText($tempPath,$json,$encoding);Move-Item -LiteralPath $tempPath -Destination $path -Force}
 catch{if(Test-Path -LiteralPath $tempPath){Remove-Item -LiteralPath $tempPath -Force -ErrorAction SilentlyContinue};throw}
}
function New-MacroFilePath([string]$folder) {
 if([string]::IsNullOrWhiteSpace($folder)){throw 'A macro folder is required.'}
 $fileName='Macro_{0}_{1}.json' -f (Get-Date -Format 'yyyyMMdd_HHmmss_fff'),([Guid]::NewGuid().ToString('N').Substring(0,6))
 Join-Path $folder $fileName
}
function Import-MacroRecord([string]$path) {
 if([string]::IsNullOrWhiteSpace($path) -or !(Test-Path -LiteralPath $path -PathType Leaf)){throw ("Macro file was not found: {0}" -f $path)}
 $saved=Get-Content -LiteralPath $path -Raw -ErrorAction Stop|ConvertFrom-Json -ErrorAction Stop
 if($null -eq $saved -or $null -eq $saved.Events){throw 'Macro JSON must contain an Events array.'}
 $duration=0;if($null -ne $saved.Duration){$duration=[int]$saved.Duration;if($duration -lt 0){throw 'Macro duration cannot be negative.'}}
 $events=New-Object 'System.Collections.Generic.List[object]';$lastAt=-1;$maxAt=0.0;$endMarker=$false
 foreach($event in @($saved.Events)){
  if($events.Count -ge 1000000){throw 'Macro has more than 1,000,000 events.'}
  if($null -eq $event -or $null -eq $event.At -or $null -eq $event.Kind -or $null -eq $event.Code -or $null -eq $event.Down){throw 'Every macro event must have At, Kind, Code and Down fields.'}
  $at=0;$kind=0;$code=0;if(![int]::TryParse([string]$event.At,[ref]$at) -or ![int]::TryParse([string]$event.Kind,[ref]$kind) -or ![int]::TryParse([string]$event.Code,[ref]$code) -or $event.Down -isnot [bool]){throw 'Macro event fields must use integer At/Kind/Code and Boolean Down values.'}
  if($at -lt 0){throw 'Macro event times cannot be negative.'};if($at -lt $lastAt){throw 'Macro events are out of chronological order.'};$lastAt=$at
  if($kind -notin @(1,2,3,4,5,6,7,8,100)){throw ("Unsupported macro event kind: {0}" -f $kind)};if($kind -eq 100 -and ($code -lt 1 -or $code -gt 255)){throw 'Keyboard virtual-key codes must be between 1 and 255.'}
  $normalized=[pscustomobject]@{At=$at;Kind=$kind;Code=$code;Down=[bool]$event.Down}
  if($kind -eq 7){$x=0;$y=0;if($null -eq $event.X -or $null -eq $event.Y -or ![int]::TryParse([string]$event.X,[ref]$x) -or ![int]::TryParse([string]$event.Y,[ref]$y)){throw 'Mouse movement events must contain integer X and Y coordinates.'};$normalized|Add-Member -NotePropertyName X -NotePropertyValue $x;$normalized|Add-Member -NotePropertyName Y -NotePropertyValue $y}
  if($kind -eq 8){$endMarker=$true};if($at -gt $maxAt){$maxAt=$at};$events.Add($normalized)
 }
 if($events.Count -eq 0){throw 'Macro contains no events.'}
 if(!$endMarker){$endAt=[math]::Max($maxAt,$duration*1000.0);$events.Add([pscustomobject]@{At=[int]$endAt;Kind=8;Code=0;Down=$true});$maxAt=$endAt}
 $duration=[math]::Max($duration,[int][math]::Ceiling($maxAt/1000.0))
 [pscustomobject]@{Name=$(if([string]::IsNullOrWhiteSpace([string]$saved.Name)){[IO.Path]::GetFileNameWithoutExtension($path)}else{[string]$saved.Name});Duration=$duration;Events=[object[]]$events.ToArray();Path=$path}
}
if(Test-Path -LiteralPath $script:settingsPath){try{$saved=Get-Content -LiteralPath $script:settingsPath -Raw -ErrorAction Stop|ConvertFrom-Json -ErrorAction Stop;if($saved.Record){$RecordKey.Text=[string]$saved.Record};if($saved.Playback){$PlaybackKey.Text=[string]$saved.Playback};if($saved.Abort){$AbortKey.Text=[string]$saved.Abort};if($saved.Start){$StartKeyBox.Text=[string]$saved.Start};if($saved.Stop){$StopKeyBox.Text=[string]$saved.Stop};if($saved.Theme -in @('Dark','Light')){$script:themeChoice=[string]$saved.Theme};if($null -ne $saved.Duration){$script:durationPreference=[math]::Max(0,[int]$saved.Duration)}}catch{Write-AppDiagnostic ("settings load failed; defaults retained. {0}" -f $_.Exception.Message)}}
$script:mode = 'macro'; $script:state = 'idle'; $script:elapsed = 0; $script:duration = [int]$script:durationPreference; $script:clickElapsed = 0; $script:dark = ($script:themeChoice -ne 'Light'); $script:rebindTarget=$null
if($script:duration -le 0){$MacroDuration.Text='  /  ∞ (NO TIME LIMIT)';$NoLimitBtn.Content='No Limit ✓';$MacroHours.Text='00';$MacroMinutes.Text='00';$MacroSeconds.Text='00'}else{$MacroDuration.Text=('  /  {0:00}:{1:00}:{2:00}' -f [math]::Floor($script:duration/3600),([math]::Floor($script:duration/60)%60),($script:duration%60));$NoLimitBtn.Content='No Limit';$MacroHours.Text=('{0:00}' -f [math]::Floor($script:duration/3600));$MacroMinutes.Text=('{0:00}' -f ([math]::Floor($script:duration/60)%60));$MacroSeconds.Text=('{0:00}' -f ($script:duration%60))}
$script:recordedEvents=New-Object 'System.Collections.Generic.List[object]';$script:recordedDown=New-Object 'System.Collections.Generic.HashSet[string]';$script:playHeld=New-Object 'System.Collections.Generic.HashSet[string]';$script:pollDown=New-Object 'System.Collections.Generic.HashSet[string]';$script:hotkeyDown=New-Object 'System.Collections.Generic.HashSet[int]';$script:lastHotkeyAction=@{};$script:recordWatch=New-Object Diagnostics.Stopwatch;$script:playWatch=New-Object Diagnostics.Stopwatch;$script:playbackIndex=0;$script:playbackRepeatTarget=1;$script:playbackIteration=1;$script:playbackLoopBaseMs=0;$script:playbackSpanMs=0;$script:lastMoveAt=0;$script:lastPollX=[int]::MinValue;$script:lastPollY=[int]::MinValue
$script:inputFailureLogged=$false;$script:inputFailureCount=0;$script:playbackSourceName=''
$script:selectedKeys = [System.Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase);$script:selectedKeyOrder=New-Object 'System.Collections.Generic.List[string]'
$script:timer = New-Object Windows.Threading.DispatcherTimer; $script:timer.Interval = [TimeSpan]::FromSeconds(1)
$script:clickTimer = New-Object Windows.Threading.DispatcherTimer; $script:clickTimer.Interval = [TimeSpan]::FromMilliseconds(100); $script:clickElapsed=0; $script:clickDurationSec=0; $script:sequenceIndex=0
$script:clickTimer.Add_Tick({Invoke-ClickCycle})
$script:playTimer=New-Object Windows.Threading.DispatcherTimer;$script:playTimer.Interval=[TimeSpan]::FromMilliseconds(10);$script:playTimer.Add_Tick({Advance-MacroPlayback})
$script:inputPollTimer=New-Object Windows.Threading.DispatcherTimer;$script:inputPollTimer.Interval=[TimeSpan]::FromMilliseconds(30);$script:inputPollTimer.Add_Tick({Poll-DesktopInput})
$script:timer.Add_Tick({
 if ($script:state -eq 'recording' -or $script:state -eq 'playing') { $script:elapsed++; $m = [math]::Floor($script:elapsed/60); $h=[math]::Floor($m/60); $script:MacroTimer.Text = ('{0:00}:{1:00}:{2:00}' -f $h,($m%60),($script:elapsed%60));Update-TimerRing; if ($script:duration -gt 0) { $script:MacroDuration.Text = '  /  ' + ('{0:00}:{1:00}:{2:00}' -f [math]::Floor($script:duration/3600),([math]::Floor($script:duration/60)%60),($script:duration%60)); if ($script:elapsed -ge $script:duration) { if($script:state -eq 'recording'){Stop-MacroRecording}else{Stop-MacroPlayback 'duration-limit'} } } }
 if ($script:state -eq 'clicking') { $script:clickElapsed++; $script:ClickIdle.Text = '●  CLICKING · ' + $script:clickElapsed + 's';if($script:clickDurationSec -gt 0 -and $script:clickElapsed -ge $script:clickDurationSec){Stop-ClickerRun} }
})
function Set-Mode([string]$mode) {
 if($mode -eq 'macro' -and $script:state -eq 'clicking'){Stop-ClickerRun}
 if($mode -eq 'clicker' -and $script:state -eq 'recording'){Stop-MacroRecording}elseif($mode -eq 'clicker' -and $script:state -eq 'playing'){Stop-MacroPlayback}
 if($mode -eq 'clicker' -and $script:state -eq 'paused'){if($script:pausedFrom -eq 'recording'){$script:state='recording';Stop-MacroRecording}elseif($script:pausedFrom -eq 'playing'){$script:state='playing';Stop-MacroPlayback}}
 $script:mode=$mode;$activeBg=if($script:dark){'#153E62'}else{'#DCEBFC'};$activeFg=if($script:dark){'#A8DCFF'}else{'#000000'};$inactiveBg=if($script:dark){'#263448'}else{'#E6EDF5'};$inactiveFg=if($script:dark){'#EDF4FF'}else{'#000000'}
 if($mode -eq 'macro'){ $script:MacroView.Visibility='Visible';$script:ClickView.Visibility='Collapsed';$script:MacroTab.Background=$activeBg;$script:MacroTab.Foreground=$activeFg;$script:MacroTab.BorderBrush=if($script:dark){'#318CE5'}else{'#78AEE8'};$script:ClickTab.Background=$inactiveBg;$script:ClickTab.Foreground=$inactiveFg;$script:ClickTab.BorderBrush=if($script:dark){'#465A73'}else{'#C5D0DD'} }
 else { $script:MacroView.Visibility='Collapsed';$script:ClickView.Visibility='Visible';$script:ClickTab.Background=$activeBg;$script:ClickTab.Foreground=$activeFg;$script:ClickTab.BorderBrush=if($script:dark){'#318CE5'}else{'#78AEE8'};$script:MacroTab.Background=$inactiveBg;$script:MacroTab.Foreground=$inactiveFg;$script:MacroTab.BorderBrush=if($script:dark){'#465A73'}else{'#C5D0DD'} }
 Register-GlobalHotkeys
}
$script:MacroTab.Add_Click({Set-Mode 'macro'}); $script:ClickTab.Add_Click({Set-Mode 'clicker'})
$script:CloseBtn.Add_Click({$window.Close()}); $script:MinBtn.ToolTip='Minimize to taskbar; configured global hotkeys stay active.'; $script:MinBtn.Add_Click({$window.WindowState='Minimized'})
$script:ThemeBtn.Add_Click({Set-Theme (-not $script:dark)})
$script:SpeedSlider.Add_ValueChanged({$raw=[double]$script:SpeedSlider.Value;$display=[math]::Round($raw,1);if([math]::Abs($raw-1.0) -lt 0.0001){$script:SpeedText.Text=('{0:0.0}x (Normal)' -f $display)}else{$script:SpeedText.Text=('{0:0.0}x' -f $display)}})
$script:CpsSlider.Add_ValueChanged({if($script:CpsBox){$script:CpsBox.Text=[string][int]$script:CpsSlider.Value;Update-ClickRate}})
$script:RecordBtn.Add_Click({Toggle-MacroRecord})
$script:PlayBtn.ToolTip='The configured Playback Key plays the most recently recorded or saved macro.';$script:PlayBtn.Add_Click({Toggle-MacroPlayback})
$script:PauseBtn.Add_Click({Toggle-MacroPause})
$script:ForceBtn.Add_Click({if($script:state -eq 'recording' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording')){Stop-MacroRecording}elseif($script:state -eq 'playing' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'playing')){Stop-MacroPlayback}else{$script:state='idle';$script:timer.Stop()};$script:PauseBtn.Content="Ⅱ  PAUSE`nF9";Update-RecorderBindings})
$script:window = $window
function Set-NoLimit { $script:duration=0;$MacroHours.Text='00';$MacroMinutes.Text='00';$MacroSeconds.Text='00';$MacroDuration.Text='  /  ∞ (NO TIME LIMIT)';$NoLimitBtn.Content='No Limit ✓';Update-TimerRing;Save-HotkeySettings }
function Set-ManualDuration {
 $h=0;$m=0;$s=0
 if(![int]::TryParse($MacroHours.Text,[ref]$h) -or ![int]::TryParse($MacroMinutes.Text,[ref]$m) -or ![int]::TryParse($MacroSeconds.Text,[ref]$s) -or $h -lt 0 -or $h -gt 999 -or $m -lt 0 -or $m -gt 59 -or $s -lt 0 -or $s -gt 59 -or ($h+$m+$s) -eq 0){[void][Windows.MessageBox]::Show('Enter a duration from 00:00:01 through 999:59:59.','Manual timer',[Windows.MessageBoxButton]::OK,[Windows.MessageBoxImage]::Warning);return}
 $script:duration=($h*3600)+($m*60)+$s;$NoLimitBtn.Content='No Limit';$MacroDuration.Text=('  /  {0:00}:{1:00}:{2:00}' -f $h,$m,$s);Update-TimerRing;Save-HotkeySettings
}
function Update-LoopControls { $LoopCountBox.IsEnabled=[bool]$LoopCount.IsChecked;if($LoopCount.IsChecked){$LoopCountBox.ToolTip='Number of total playback passes'}else{$LoopCountBox.ToolTip='Select Loop Count to edit total playback passes'} }
function Get-PlaybackRepeatTarget { if($LoopInf.IsChecked){return -1};if($LoopCount.IsChecked){$n=1;if(![int]::TryParse($LoopCountBox.Text,[ref]$n) -or $n -lt 1){$n=1};return [math]::Min(99999,$n)};return 1 }
function Get-LoopAction([int]$iteration,[int]$target){if($iteration -lt 1){throw 'Playback iteration must be one or greater.'};if($target -eq 0){throw 'Playback repeat target cannot be zero.'};if($target -lt 0 -or $iteration -lt $target){return 'Repeat'};return 'Stop'}
function Update-TimerRing {
 $duration=[int]$script:duration;$elapsed=[math]::Max(0,[int]$script:elapsed)
 if($duration -le 0 -or $elapsed -le 0){$TimerProgressPath.Data=$null;return}
 $ratio=[math]::Min(1.0,($elapsed/[double]$duration))
 if($ratio -ge 1.0){$TimerProgressPath.Data=[Windows.Media.EllipseGeometry]::new([Windows.Point]::new(27,27),23,23);return}
 $angle=(-90+(360*$ratio))*[math]::PI/180.0;$end=[Windows.Point]::new((27+(23*[math]::Cos($angle))),(27+(23*[math]::Sin($angle))))
 $arc=[Windows.Media.ArcSegment]::new();$arc.Point=$end;$arc.Size=[Windows.Size]::new(23,23);$arc.IsLargeArc=($ratio -gt 0.5);$arc.SweepDirection=[Windows.Media.SweepDirection]::Clockwise
 $figure=[Windows.Media.PathFigure]::new();$figure.StartPoint=[Windows.Point]::new(27,4);[void]$figure.Segments.Add($arc)
 $geometry=[Windows.Media.PathGeometry]::new();[void]$geometry.Figures.Add($figure);$TimerProgressPath.Data=$geometry
}
function Start-SavedMacroPlayback([string]$path) {
 try{$macro=Import-MacroRecord $path;$macroEvents=[object[]]$macro.Events;$macroName=[string]$macro.Name
  $inputEvents=@($macroEvents|Where-Object{[int]$_.Kind -ne 8})
  if($inputEvents.Count -eq 0){$script:MacroStatus.Text='●  SAVED MACRO HAS NO INPUTS';Write-AppDiagnostic ("history run refused path={0} reason=no-inputs" -f $path);return}
  if($script:state -eq 'playing' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'playing')){Stop-MacroPlayback 'switch-history'}elseif($script:state -eq 'recording' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording')){Stop-MacroRecording}
  $script:playbackEvents=[object[]]$macroEvents;$script:playbackSourceName=$macroName
  Write-AppDiagnostic ("history run loaded path={0} name={1} inputs={2} totalEvents={3} arrayType={4}" -f $path,$macroName,$inputEvents.Count,$script:playbackEvents.Count,$script:playbackEvents.GetType().FullName)
  Start-MacroPlayback $true
 }catch{$script:MacroStatus.Text='●  SAVED MACRO COULD NOT LOAD';Write-AppDiagnostic ("history run failed path={0} error={1}" -f $path,$_.Exception.Message)}
}
function Show-RenameMacroDialog([string]$currentName) {
 $dialog=New-Object Windows.Window;$dialog.Title='Rename macro';$dialog.Width=360;$dialog.Height=145;$dialog.ResizeMode='NoResize';$dialog.WindowStartupLocation='CenterOwner';$dialog.Owner=$script:window
 $panel=New-Object Windows.Controls.StackPanel;$panel.Margin='14';$box=New-Object Windows.Controls.TextBox;$box.Text=$currentName;$box.Margin='0,4,0,10';$panel.Children.Add($box)|Out-Null
 $buttons=New-Object Windows.Controls.StackPanel;$buttons.Orientation='Horizontal';$buttons.HorizontalAlignment='Right'
 $ok=New-Object Windows.Controls.Button;$ok.Content='Save';$ok.Width=76;$ok.IsDefault=$true;$ok.Tag=$dialog;$ok.Add_Click({param($sender,$e)$sender.Tag.DialogResult=$true});$buttons.Children.Add($ok)|Out-Null
 $cancel=New-Object Windows.Controls.Button;$cancel.Content='Cancel';$cancel.Width=76;$cancel.IsCancel=$true;$cancel.Tag=$dialog;$cancel.Add_Click({param($sender,$e)$sender.Tag.DialogResult=$false});$buttons.Children.Add($cancel)|Out-Null
 $panel.Children.Add($buttons)|Out-Null;$dialog.Content=$panel;if($dialog.ShowDialog()){$value=$box.Text.Trim();if($value.Length -gt 80){$value=$value.Substring(0,80)};return $value};return $null
}
function Rename-SavedMacroFromRow($sender) {
 $row=$sender.Parent;$path=[string]$row.Tag;$titleBlock=$row.Children[0];$newName=Show-RenameMacroDialog $titleBlock.Text;if(!$newName){return}
 try{$savedData=Get-Content -LiteralPath $path -Raw|ConvertFrom-Json;$savedData.Name=$newName;Write-JsonAtomically $savedData $path;$titleBlock.Text=$newName}
 catch{[void][Windows.MessageBox]::Show(('Could not save the new macro name.`n{0}' -f $_.Exception.Message),'Rename macro',[Windows.MessageBoxButton]::OK,[Windows.MessageBoxImage]::Error)}
}
function Remove-SavedMacroFromRow($sender) {
 $row=$sender.Parent;$path=[string]$row.Tag
 try{if($path -and (Test-Path -LiteralPath $path)){Remove-Item -LiteralPath $path -Force -ErrorAction Stop};$list=$row.Parent;$list.Children.Remove($row)|Out-Null;if($list.Children.Count -eq 0){$list.Children.Add($HistoryEmpty)|Out-Null}}
 catch{Write-AppDiagnostic ("saved macro delete failed path={0} error={1}" -f $path,$_.Exception.Message);[void][Windows.MessageBox]::Show(('Could not delete the saved macro.`n{0}' -f $_.Exception.Message),'Delete macro',[Windows.MessageBoxButton]::OK,[Windows.MessageBoxImage]::Error)}
}
function Add-SavedMacro([string]$name,[int]$duration,$events,[string]$path) {
 # Older macro files may end at their last input. Add a silent end marker so
 # playback keeps the original recorded duration, including quiet time.
 $events=@($events);$hasEndMarker=@($events|Where-Object{[int]$_.Kind -eq 8}).Count -gt 0
 if(!$hasEndMarker){$lastAt=0.0;foreach($event in $events){if([double]$event.At -gt $lastAt){$lastAt=[double]$event.At}};$endAt=[math]::Max($lastAt,[math]::Max(0,$duration)*1000.0);$events+=,[pscustomobject]@{At=[int]$endAt;Kind=8;Code=0;Down=$true}}
 if($HistoryEmpty -and $HistoryList.Children.Contains($HistoryEmpty)){$HistoryList.Children.Remove($HistoryEmpty)}
 $row=New-Object Windows.Controls.StackPanel;$row.Orientation='Horizontal';$row.Tag=$path
 $title=New-Object Windows.Controls.TextBlock;$title.Text=$name;$title.Width=440;$title.Margin='4,7';$title.Foreground=ConvertTo-Brush $(if($script:dark){'#EDF4FF'}else{'#000000'});$row.Children.Add($title)|Out-Null
 $inputCount=@($events|Where-Object{$_.Kind -ne 8}).Count;$detail=New-Object Windows.Controls.TextBlock;$detail.Text=('Inputs: {0} · Duration: {1:00}:{2:00}:{3:00}' -f $inputCount,[math]::Floor($duration/3600),([math]::Floor($duration/60)%60),($duration%60));$detail.Width=260;$detail.Margin='4,7';$detail.Foreground=ConvertTo-Brush $(if($script:dark){'#EDF4FF'}else{'#000000'});$row.Children.Add($detail)|Out-Null
 $run=New-Object Windows.Controls.Button;$run.Content='Run';$run.Width=48;$run.Tag=$path;$run.Add_Click({param($sender,$e) Start-SavedMacroPlayback ([string]$sender.Tag)});$row.Children.Add($run)|Out-Null
 $rename=New-Object Windows.Controls.Button;$rename.Content='Rename';$rename.Width=48;$rename.Padding='1,5';$rename.FontSize=10;$rename.ToolTip='Rename this saved macro';$rename.Margin='4,0,0,0';$rename.Add_Click({param($sender,$e)
  Rename-SavedMacroFromRow $sender
 });$row.Children.Add($rename)|Out-Null
 $delete=New-Object Windows.Controls.Button;$delete.Content='×';$delete.ToolTip='Delete saved macro';$delete.Add_Click({param($sender,$e)Remove-SavedMacroFromRow $sender});$row.Children.Add($delete)|Out-Null
 $HistoryList.Children.Add($row)|Out-Null
}
function Save-CurrentMacro {
 if($script:state -eq 'recording' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording')){Stop-MacroRecording}
 $events=@($script:recordedEvents.ToArray());$inputEvents=@($events|Where-Object{[int]$_.Kind -ne 8})
 if($inputEvents.Count -eq 0){$MacroStatus.Text='●  RECORD A MACRO FIRST';return}
 $lastAt=0.0;foreach($event in $events){if([double]$event.At -gt $lastAt){$lastAt=[double]$event.At}};$recordedSeconds=[int][math]::Ceiling($lastAt/1000.0)
 $folder=Join-Path (Split-Path $script:settingsPath -Parent) 'Macros';$path=New-MacroFilePath $folder;$name=Split-Path -Leaf $path
 try{$data=[ordered]@{Name=$name;Duration=$recordedSeconds;Events=$events};Write-JsonAtomically $data $path;Add-SavedMacro $name $recordedSeconds $events $path;Write-AppDiagnostic ("macro saved path={0} inputs={1} duration={2}" -f $path,$inputEvents.Count,$recordedSeconds)}
 catch{$MacroStatus.Text='●  SAVE FAILED';Write-AppDiagnostic ("macro save failed path={0} error={1}" -f $path,$_.Exception.Message);[void][Windows.MessageBox]::Show(('Could not save the macro.`n{0}' -f $_.Exception.Message),'Save macro',[Windows.MessageBoxButton]::OK,[Windows.MessageBoxImage]::Error)}
}
function Update-ClickRate {
 $cps=[math]::Max(1,[int]$CpsSlider.Value)
 if($TurboCheck.IsChecked){$ms=1;$IntervalText.Text='Interval: 1 ms · TURBO'}else{$ms=[math]::Max(1,[int][math]::Round(1000/$cps));$IntervalText.Text="Interval: $ms ms"}
 $script:clickTimer.Interval=[TimeSpan]::FromMilliseconds($ms)
}
function Get-VirtualKeyCode([string]$key) {
 $key=Normalize-Hotkey $key
 if($key -match '^[A-Z]$'){return [int][char]$key}
 if($key -match '^[0-9]$'){return 0x30+[int]$key}
 if($key -match '^F([1-9]|1[0-9]|2[0-4])$'){return 0x70+([int]$key.Substring(1)-1)}
 if($key -match '^NUM(?:PAD)?([0-9])$'){return 0x60+[int]$matches[1]}
 $map=@{'ESC'=0x1B;'SPACE'=0x20;'ENTER'=0x0D;'TAB'=0x09;'BACKSPACE'=0x08;'DEL'=0x2E;'LEFT'=0x25;'UP'=0x26;'RIGHT'=0x27;'DOWN'=0x28;'HOME'=0x24;'END'=0x23;'PAGEUP'=0x21;'PAGEDOWN'=0x22;'INSERT'=0x2D;'CAPSLOCK'=0x14;'NUMLOCK'=0x90;'SCROLLLOCK'=0x91;'PRINTSCREEN'=0x2C;'PAUSE'=0x13;'CTRL'=0x11;'SHIFT'=0x10;'ALT'=0x12;'WIN'=0x5B;'MENU'=0x5D;'NUMADD'=0x6B;'NUMSUBTRACT'=0x6D;'NUMMULTIPLY'=0x6A;'NUMDIVIDE'=0x6F;'NUMDECIMAL'=0x6E;'-'=0xBD;'='=0xBB;'['=0xDB;']'=0xDD;'\'=0xDC;';'=0xBA;"'"=0xDE;','=0xBC;'.'=0xBE;'/'=0xBF;'~'=0xC0}
 if($map.ContainsKey($key)){return [int]$map[$key]}
 try{$wpfKey=[System.Enum]::Parse([Windows.Input.Key],$key,$true);$vk=[Windows.Input.KeyInterop]::VirtualKeyFromKey($wpfKey);if($vk -gt 0){return [int]$vk}}catch{return 0}
 return 0
}
function Register-GlobalHotkeys {
 if(!$script:hotkeySource){return}
 foreach($id in @(101,102,201,202,203,204)){[void][MacroMasterInput]::UnregisterHotKey($script:hotkeySource.Handle,$id)}
 $script:macroRecordRegistered=$false;$script:macroPlayRegistered=$false;$script:macroAbortRegistered=$false;$script:pauseHotkeyRegistered=$false;$script:startHotkeyRegistered=$false;$script:stopHotkeyRegistered=$false
 if($script:rebindTarget){return}
 if($script:mode -eq 'macro') {
  $recordVk=Get-VirtualKeyCode $RecordKey.Text;$playVk=Get-VirtualKeyCode $PlaybackKey.Text;$abortVk=Get-VirtualKeyCode $AbortKey.Text
  if($recordVk -gt 0){$script:macroRecordRegistered=[MacroMasterInput]::RegisterHotKey($script:hotkeySource.Handle,201,0x4000,[uint32]$recordVk)}
  if($playVk -gt 0 -and $playVk -ne $recordVk){$script:macroPlayRegistered=[MacroMasterInput]::RegisterHotKey($script:hotkeySource.Handle,202,0x4000,[uint32]$playVk)}
  if($abortVk -gt 0 -and $abortVk -ne $recordVk -and $abortVk -ne $playVk){$script:macroAbortRegistered=[MacroMasterInput]::RegisterHotKey($script:hotkeySource.Handle,203,0x4000,[uint32]$abortVk)}
  $pauseVk=Get-VirtualKeyCode 'F9';if($pauseVk -ne $recordVk -and $pauseVk -ne $playVk -and $pauseVk -ne $abortVk){$script:pauseHotkeyRegistered=[MacroMasterInput]::RegisterHotKey($script:hotkeySource.Handle,204,0x4000,[uint32]$pauseVk)}
  if($recordVk -le 0){$RecordBtn.ToolTip='Unsupported record key; choose a key shown in the hotkey editor.'}elseif(!$script:macroRecordRegistered){$RecordBtn.ToolTip="$($RecordKey.Text) conflicts or is reserved; the input-hook fallback is active."}else{$RecordBtn.ToolTip="Press $($RecordKey.Text) to start or stop recording."}
  if($playVk -le 0){$PlayBtn.ToolTip='Unsupported playback key; choose a key shown in the hotkey editor.'}elseif($playVk -eq $recordVk){$PlayBtn.ToolTip='Playback and Record use the same key; choose different keys.'}elseif(!$script:macroPlayRegistered){$PlayBtn.ToolTip="$($PlaybackKey.Text) conflicts or is reserved; the input-hook fallback is active."}else{$PlayBtn.ToolTip="Press $($PlaybackKey.Text) to start or stop playback."}
  if($abortVk -le 0){$ForceBtn.ToolTip='Unsupported stop key; choose a key shown in the hotkey editor.'}elseif($abortVk -eq $recordVk -or $abortVk -eq $playVk){$ForceBtn.ToolTip='Stop/Abort must use a different key from Record and Playback.'}elseif(!$script:macroAbortRegistered){$ForceBtn.ToolTip="$($AbortKey.Text) conflicts or is reserved; the input-hook fallback is active."}else{$ForceBtn.ToolTip="Press $($AbortKey.Text) to stop recording or playback."}
  if(!$script:pauseHotkeyRegistered){$PauseBtn.ToolTip='F9 conflicts with a configured Macro key; change that key to use Pause.'}else{$PauseBtn.ToolTip='Press F9 to pause or resume recording/playback.'}
  Write-AppDiagnostic ("hotkeys mode=macro record={0}:{1} play={2}:{3} abort={4}:{5} pause=F9:{6} hook={7}" -f $RecordKey.Text,$script:macroRecordRegistered,$PlaybackKey.Text,$script:macroPlayRegistered,$AbortKey.Text,$script:macroAbortRegistered,$script:pauseHotkeyRegistered,$script:hookReady)
  return
 }
 if($script:mode -ne 'clicker'){return}
 if($script:state -eq 'clicking'){$vk=Get-VirtualKeyCode $StopKeyBox.Text;if($vk -gt 0){$script:stopHotkeyRegistered=[MacroMasterInput]::RegisterHotKey($script:hotkeySource.Handle,102,0x4000,[uint32]$vk)};if(!$script:stopHotkeyRegistered){$StopHint.Text="Stop key $($StopKeyBox.Text) uses input-hook fallback"}}else{$vk=Get-VirtualKeyCode $StartKeyBox.Text;if($vk -gt 0){$script:startHotkeyRegistered=[MacroMasterInput]::RegisterHotKey($script:hotkeySource.Handle,101,0x4000,[uint32]$vk)};if(!$script:startHotkeyRegistered){$StartHint.Text="Start key $($StartKeyBox.Text) uses input-hook fallback"}}
 Write-AppDiagnostic ("hotkeys mode=clicker start={0}:{1} stop={2}:{3} hook={4}" -f $StartKeyBox.Text,$script:startHotkeyRegistered,$StopKeyBox.Text,$script:stopHotkeyRegistered,$script:hookReady)
}
function Invoke-TargetDown([string]$target) {
 switch($target.ToUpperInvariant()){'LEFT CLICK'{[MacroMasterInput]::MouseDown(1);Test-LastInputSend 'Auto Clicker mouse down';return}'RIGHT CLICK'{[MacroMasterInput]::MouseDown(2);Test-LastInputSend 'Auto Clicker mouse down';return}'MIDDLE CLICK'{[MacroMasterInput]::MouseDown(3);Test-LastInputSend 'Auto Clicker mouse down';return}'M4 SIDE BUTTON'{[MacroMasterInput]::MouseDown(4);Test-LastInputSend 'Auto Clicker mouse down';return}'M5 SIDE BUTTON'{[MacroMasterInput]::MouseDown(5);Test-LastInputSend 'Auto Clicker mouse down';return}'SCROLL UP'{[MacroMasterInput]::Wheel(120);Test-LastInputSend 'Auto Clicker wheel';return}default{$vk=Get-VirtualKeyCode $target;if($vk -gt 0){[MacroMasterInput]::KeyDown($vk);Test-LastInputSend 'Auto Clicker key down'}}}
}
function Invoke-TargetUp([string]$target) {
 switch($target.ToUpperInvariant()){'LEFT CLICK'{[MacroMasterInput]::MouseUp(1);Test-LastInputSend 'Auto Clicker mouse up';return}'RIGHT CLICK'{[MacroMasterInput]::MouseUp(2);Test-LastInputSend 'Auto Clicker mouse up';return}'MIDDLE CLICK'{[MacroMasterInput]::MouseUp(3);Test-LastInputSend 'Auto Clicker mouse up';return}'M4 SIDE BUTTON'{[MacroMasterInput]::MouseUp(4);Test-LastInputSend 'Auto Clicker mouse up';return}'M5 SIDE BUTTON'{[MacroMasterInput]::MouseUp(5);Test-LastInputSend 'Auto Clicker mouse up';return}'SCROLL UP'{return}default{$vk=Get-VirtualKeyCode $target;if($vk -gt 0){[MacroMasterInput]::KeyUp($vk);Test-LastInputSend 'Auto Clicker key up'}}}
}
function Test-LastInputSend([string]$operation) {
 if([MacroMasterInput]::LastSendInputCount -eq 1){return $true}
 $script:inputFailureCount++;if(!$script:inputFailureLogged){$script:inputFailureLogged=$true;$errorCode=[MacroMasterInput]::LastSendInputError;Write-AppDiagnostic ("input injection rejected operation={0} error={1}; target may reject synthetic input or require matching elevation" -f $operation,$errorCode);if($script:mode -eq 'macro'){$MacroStatus.Text='●  WINDOWS REJECTED INPUT'}else{$ClickIdle.Text='●  WINDOWS REJECTED INPUT'}};return $false
}
function Invoke-TargetPulse([string]$target) {Invoke-TargetDown $target;Invoke-TargetUp $target}
function Invoke-ClickCycle {
 if($script:state -ne 'clicking'){return}
 $targets=@($script:selectedKeyOrder)
 if($targets.Count -eq 0){Stop-ClickerRun;return}
 if($SimRadio.IsChecked){foreach($target in $targets){Invoke-TargetDown ([string]$target)};foreach($target in $targets){Invoke-TargetUp ([string]$target)}}else{$target=[string]$targets[$script:sequenceIndex%$targets.Count];Invoke-TargetPulse $target;$script:sequenceIndex++}
}
function Start-ClickerRun {
 $targets=@($script:selectedKeyOrder);if($targets.Count -eq 0){$ClickStatus.Text='SELECT INPUT';$ClickIdle.Text='Choose at least one key or mouse button';return}
 $script:clickDurationSec=0
 if($TimerRadio.IsChecked){$h=0;$m=0;$s=0;if(![int]::TryParse($HoursBox.Text,[ref]$h) -or ![int]::TryParse($MinutesBox.Text,[ref]$m) -or ![int]::TryParse($SecondsBox.Text,[ref]$s) -or $h -lt 0 -or $h -gt 999 -or $m -lt 0 -or $m -gt 59 -or $s -lt 0 -or $s -gt 59 -or ($h+$m+$s) -eq 0){$ClickStatus.Text='SET A VALID DURATION';$ClickIdle.Text='Use 00–59 minutes/seconds and a duration above zero';return};$script:clickDurationSec=($h*3600)+($m*60)+$s}
 $script:state='clicking';$script:clickElapsed=0;$script:sequenceIndex=0;$ClickStatus.Text='RUNNING';$ClickIdle.Text='●  CLICKING · 0s';$StartClickBtn.IsEnabled=$false;$StopClickBtn.IsEnabled=$true;$StartClickBtn.Background='#24465B';$StartClickBtn.BorderBrush='#56B7E9';$StopClickBtn.Background='#D43348';$StopClickBtn.BorderBrush='#FF6978';Update-ClickerBindings;Update-ClickRate;$script:clickTimer.Start();$script:timer.Start()
}
function Stop-ClickerRun {
 $script:clickTimer.Stop();if($script:state -eq 'clicking'){$script:state='idle'};$ClickStatus.Text='READY';$ClickIdle.Text='●  IDLE / READY';$StartClickBtn.IsEnabled=$true;$StartClickBtn.Background='#087342';$StartClickBtn.BorderBrush='#26C97B';$StopClickBtn.Background='#A92C3E';$StopClickBtn.BorderBrush='#ED5263';Update-ClickerBindings;if($script:MacroStatus.Text -notmatch 'RECORDING|PLAYING|PAUSED'){$script:timer.Stop()}
}
function Adjust-Cps([int]$delta){$script:CpsSlider.Value=[math]::Max(1,[math]::Min(100,$script:CpsSlider.Value+$delta))}
function Toggle-Selected([string]$key,$button) {
 if($script:selectedKeys.Contains($key)) {
  $script:selectedKeys.Remove($key)|Out-Null;[void]$script:selectedKeyOrder.Remove($key)
  $button.Background=$(if($script:dark){'#263448'}else{'#E6EDF5'})
  $button.Foreground=$(if($script:dark){'#EDF4FF'}else{'#000000'})
  $button.BorderBrush=$(if($script:dark){'#465A73'}else{'#C5D0DD'})
  Set-KeyTextColor $button ([string]$button.Foreground)
 } else {
  $script:selectedKeys.Add($key)|Out-Null;[void]$script:selectedKeyOrder.Add($key)
  $button.Background='#FFD12F';$button.Foreground='#000000';$button.BorderBrush='#FFE477'
  Set-KeyTextColor $button '#000000'
 }
 $script:SelectedSummary.Text='Selected: '+(($script:selectedKeys | Sort-Object) -join ' · ')
}
$NoLimitBtn.Add_Click({Set-NoLimit});$TimerResetBtn.Add_Click({$script:elapsed=0;$MacroTimer.Text='00:00:00';Update-TimerRing;if($script:state -eq 'recording' -or $script:state -eq 'playing'){$script:timer.Start()}});$LoopInf.Add_Click({Update-LoopControls});$LoopCount.Add_Click({Update-LoopControls});$LoopCountBox.Add_LostKeyboardFocus({$n=1;if(![int]::TryParse($LoopCountBox.Text,[ref]$n) -or $n -lt 1){$n=1};$n=[math]::Min(99999,$n);$LoopCountBox.Text=[string]$n});$ManualBtn.Add_Click({Set-ManualDuration});$SaveBtn.Add_Click({Save-CurrentMacro})
$CpsBox.Add_LostKeyboardFocus({$n=0;if(![int]::TryParse($CpsBox.Text,[ref]$n)){$n=[int]$CpsSlider.Value};$n=[math]::Max(1,[math]::Min(100,$n));$CpsSlider.Value=$n;$CpsBox.Text=[string]$n})
$StartClickBtn.Add_Click({Start-ClickerRun});$StopClickBtn.Add_Click({Stop-ClickerRun});$LeftMouse.Add_Click({param($sender,$e)Toggle-Selected $sender.Content.ToString() $sender});$RightMouse.Add_Click({param($sender,$e)Toggle-Selected $sender.Content.ToString() $sender});$MiddleMouse.Add_Click({param($sender,$e)Toggle-Selected $sender.Content.ToString() $sender});$WheelMouse.Add_Click({param($sender,$e)Toggle-Selected $sender.Content.ToString() $sender});$Side4Mouse.Add_Click({param($sender,$e)Toggle-Selected $sender.Content.ToString() $sender});$Side5Mouse.Add_Click({param($sender,$e)Toggle-Selected $sender.Content.ToString() $sender});$TurboCheck.Add_Click({Update-ClickRate})
$ResetBtn.Add_Click({Reset-AppState})
$RecordMouseMovement.Add_Checked({if($script:state -eq 'recording'){[MacroMasterInput]::CaptureMouseMovement=$true}});$RecordMouseMovement.Add_Unchecked({[MacroMasterInput]::CaptureMouseMovement=$false})
$CpsDown.Add_Click({Adjust-Cps -1});$CpsUp.Add_Click({Adjust-Cps 1})
function Add-KeyboardLayout($container,$rows,[string]$layoutMode) {
 $widths=@{'Esc'=44;'Del'=50;'Backspace'=78;'Tab'=58;'['=34;']'=34;'\'=34;'Caps'=64;"'"=34;'Enter'=72;'Shift'=78;'Ctrl'=54;'Win'=48;'Alt'=48;'Space'=214;'Menu'=48}
 $rowIndex=0
 foreach($rowKeys in $rows) {
  $row=New-Object Windows.Controls.StackPanel
  $row.Orientation='Horizontal';$offsets=@(0,0,12,21,12,0);$row.Margin=('{0},1,0,1' -f $offsets[$rowIndex])
  foreach($key in $rowKeys) {
   $b=New-Object Windows.Controls.Button
   $label=New-Object Windows.Controls.TextBlock;$label.Text=[string]$key;$label.Foreground=ConvertTo-Brush '#000000';$label.HorizontalAlignment='Center';$label.VerticalAlignment='Center';$label.IsHitTestVisible=$false
   $b.Content=$label;$b.Tag='virtual-key';$b.Style=$window.Resources.Item('KeyButton');$b.Height=29
   if($widths.ContainsKey([string]$key)){$b.Width=$widths[[string]$key]}elseif([string]$key -match '^F\d+$'){$b.Width=41}else{$b.Width=42}
   if($layoutMode -eq 'recorder') {$b.Add_Click({param($sender,$e) [void](Apply-VisualKey (Get-KeyText $sender))})}
   if($layoutMode -eq 'spam') {
    if($script:selectedKeys.Contains([string]$key)) {
     $b.Background='#FFD12F';$b.Foreground='#000000';$b.BorderBrush='#FFE477'
    } else {
     $b.Background=$(if($script:dark){'#263448'}else{'#E6EDF5'})
     $b.Foreground=$(if($script:dark){'#EDF4FF'}else{'#000000'})
     $b.BorderBrush=$(if($script:dark){'#465A73'}else{'#C5D0DD'})
    }
    $b.Add_Click({param($sender,$e) $keyText=Get-KeyText $sender;if(!(Apply-VisualKey $keyText)){Toggle-Selected $keyText $sender}})
   }
   $row.Children.Add($b)|Out-Null
  }
  $container.Children.Add($row)|Out-Null;$rowIndex++
 }
}
$keyboardRows=@();$keyboardRows+=,@('Esc','F1','F2','F3','F4','F5','F6','F7','F8','F9','F10','F11','F12','Del');$keyboardRows+=,@('~','1','2','3','4','5','6','7','8','9','0','-','=','Backspace');$keyboardRows+=,@('Tab','Q','W','E','R','T','Y','U','I','O','P','[',']','\');$keyboardRows+=,@('Caps','A','S','D','F','G','H','J','K','L',';',"'",'Enter');$keyboardRows+=,@('Shift','Z','X','C','V','B','N','M',',','.','/','Shift');$keyboardRows+=,@('Ctrl','Win','Alt','Space','Alt','Menu','←','↓','→')
Add-KeyboardLayout $KeyPanel $keyboardRows 'recorder';Add-KeyboardLayout $SpamKeys $keyboardRows 'spam'
# Poll virtual keys as a fallback when Windows refuses to install the low-level hook.
# The recorder only polls while another application owns the foreground window.
$script:pollKeys=@(1..254 | Where-Object {$_ -notin @(1,2,4,5,6)})
function Normalize-Hotkey([string]$value) {
 $key=$value.Trim().ToUpperInvariant()
 switch($key){'ESCAPE'{'ESC';break}'SPACEBAR'{'SPACE';break}'RETURN'{'ENTER';break}'BACK'{'BACKSPACE';break}default{$key}}
}
function Get-KeyLabel($key) {
 $name=$key.ToString()
 if($name -match '^D([0-9])$'){return $matches[1]}
 if($name -match '^NumPad([0-9])$'){return $matches[1]}
 $map=@{'Escape'='ESC';'Space'='SPACE';'Return'='ENTER';'Back'='BACKSPACE';'Delete'='DEL';'Left'='LEFT';'Right'='RIGHT';'Up'='UP';'Down'='DOWN';'Home'='HOME';'End'='END';'Prior'='PAGEUP';'PageUp'='PAGEUP';'Next'='PAGEDOWN';'PageDown'='PAGEDOWN';'Insert'='INSERT';'Capital'='CAPSLOCK';'NumLock'='NUMLOCK';'Scroll'='SCROLLLOCK';'Snapshot'='PRINTSCREEN';'Pause'='PAUSE';'Add'='NUMADD';'Subtract'='NUMSUBTRACT';'Multiply'='NUMMULTIPLY';'Divide'='NUMDIVIDE';'Decimal'='NUMDECIMAL';'Apps'='MENU';'LWin'='WIN';'RWin'='WIN';'OemComma'=',';'OemMinus'='-';'OemPeriod'='.';'OemPlus'='=';'OemSemicolon'=';';'Oem1'=';';'Oem2'='/';'OemQuestion'='/';'Oem3'='~';'OemTilde'='~';'Oem4'='[';'OemOpenBrackets'='[';'Oem5'='\';'OemPipe'='\';'OemBackslash'='\';'Oem6'=']';'OemCloseBrackets'=']';'Oem7'="'";'OemQuotes'="'";'Oem102'='\'}
 if($map.ContainsKey($name)){return $map[$name]}
 if($name -match '^(F([1-9]|1[0-9]|2[0-4])|[A-Z])$'){return $name.ToUpperInvariant()}
 try{$wpfKey=[System.Enum]::Parse([Windows.Input.Key],$name,$false);if([Windows.Input.KeyInterop]::VirtualKeyFromKey($wpfKey) -gt 0){return $name.ToUpperInvariant()}}catch{return ''}
 return ''
}
function Start-MacroRecording {
 Write-AppDiagnostic 'recording started'
 $script:recordedEvents.Clear();$script:recordedDown.Clear();$script:playbackEvents=@();$script:playbackSourceName='Current recording';$script:lastMoveAt=0;$script:recordWatch.Reset();$script:recordWatch.Start()
 $script:pollDown.Clear();$script:lastPollX=[int]::MinValue;$script:lastPollY=[int]::MinValue;$script:state='recording';[MacroMasterInput]::CaptureMouseMovement=[bool]$RecordMouseMovement.IsChecked;$script:elapsed=0;$MacroTimer.Text='00:00:00';Update-TimerRing;$MacroStatus.Text='●  RECORDING · WAITING FOR INPUT';$script:timer.Start();Update-RecorderBindings
}
function Update-RecordingCount { if($script:state -eq 'recording'){$MacroStatus.Text=('●  RECORDING · {0} INPUTS' -f $script:recordedEvents.Count)} }
function Toggle-MacroRecord { if($script:state -eq 'recording' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording')){Stop-MacroRecording}else{if($script:state -eq 'playing'){Stop-MacroPlayback};Start-MacroRecording} }
function Stop-MacroRecording {
 if($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording'){$script:state='recording'}
 if($script:state -ne 'recording'){return}
 $at=[int]$script:recordWatch.ElapsedMilliseconds
 foreach($held in @($script:recordedDown)){$parts=$held.Split(':');[void]$script:recordedEvents.Add([pscustomobject]@{At=$at;Kind=[int]$parts[0];Code=[int]$parts[1];Down=$false})}
 # Preserve the quiet tail after the last input so playback lasts as long as the recording.
 [void]$script:recordedEvents.Add([pscustomobject]@{At=$at;Kind=8;Code=0;Down=$true})
 $script:recordedDown.Clear();$script:recordWatch.Stop();[MacroMasterInput]::CaptureMouseMovement=$false;$script:state='idle';$script:timer.Stop()
 $kindSummary=($script:recordedEvents|Group-Object Kind|ForEach-Object{"$($_.Name):$($_.Count)"}) -join ',';$inputCount=@($script:recordedEvents|Where-Object{$_.Kind -ne 8}).Count;Write-AppDiagnostic ("recording stopped inputs={0} totalEvents={1} kinds={2}" -f $inputCount,$script:recordedEvents.Count,$kindSummary);$MacroStatus.Text=('●  READY · {0} INPUTS' -f $inputCount);$script:PauseBtn.Content="Ⅱ  PAUSE`nF9";Update-RecorderBindings
}
function Invoke-MacroEvent($event) {
 $kind=[int]$event.Kind;$code=[int]$event.Code;$down=[bool]$event.Down;$id="$kind`:$code"
 if($kind -eq 100){if($down){[MacroMasterInput]::KeyDown($code);Test-LastInputSend 'Macro key down';[void]$script:playHeld.Add($id)}else{[MacroMasterInput]::KeyUp($code);Test-LastInputSend 'Macro key up';[void]$script:playHeld.Remove($id)};return}
 if($kind -eq 6){if($down){[MacroMasterInput]::Wheel($code);Test-LastInputSend 'Macro wheel'};return}
 if($kind -eq 7){if(![MacroMasterInput]::SetCursorPos([int]$event.X,[int]$event.Y) -and !$script:inputFailureLogged){$script:inputFailureLogged=$true;Write-AppDiagnostic ("cursor move failed x={0} y={1} error={2}" -f $event.X,$event.Y,[Runtime.InteropServices.Marshal]::GetLastWin32Error());$MacroStatus.Text='●  WINDOWS REJECTED CURSOR MOVE'};return}
 if($kind -ge 1 -and $kind -le 5){if($down){[MacroMasterInput]::MouseDown($kind);Test-LastInputSend 'Macro mouse down';[void]$script:playHeld.Add($id)}else{[MacroMasterInput]::MouseUp($kind);Test-LastInputSend 'Macro mouse up';[void]$script:playHeld.Remove($id)}}
}
function Stop-MacroPlayback([string]$reason='manual') {
 if($reason -eq 'pass-complete' -and $script:playbackRepeatTarget -lt 0){Write-AppDiagnostic 'ignored pass-complete stop because loop mode is infinite';return}
 Write-AppDiagnostic ("playback stopped reason={0} state={1} elapsed={2}s iteration={3} target={4}" -f $reason,$script:state,$script:elapsed,$script:playbackIteration,$script:playbackRepeatTarget)
 $script:playTimer.Stop();$script:playWatch.Stop();foreach($held in @($script:playHeld)){$parts=$held.Split(':');Invoke-MacroEvent ([pscustomobject]@{Kind=[int]$parts[0];Code=[int]$parts[1];Down=$false})};$script:playHeld.Clear()
 if($script:state -eq 'playing' -or $script:state -eq 'paused'){$script:state='idle'};$script:timer.Stop();$script:playbackRepeatTarget=1;$script:playbackIteration=1;$script:playbackLoopBaseMs=0;$script:playbackSpanMs=0;$MacroStatus.Text='●  IDLE / READY';$script:PauseBtn.Content="Ⅱ  PAUSE`nF9";Update-RecorderBindings
}
function Start-MacroPlayback([bool]$waitForTarget=$false) {
 if(!$script:playbackEvents -or $script:playbackEvents.Count -eq 0){$script:playbackEvents=[object[]]$script:recordedEvents.ToArray();$script:playbackSourceName='Current recording'}
 $inputCount=@($script:playbackEvents|Where-Object{[int]$_.Kind -ne 8}).Count;if(!$script:playbackEvents -or $script:playbackEvents.Count -eq 0 -or $inputCount -eq 0){$MacroStatus.Text='●  NO INPUTS · RECORD FIRST';$PlayBtn.ToolTip='No recorded input is available. Record at least one key, click or pointer movement before playback.';Write-AppDiagnostic 'playback refused: no input events';return}
 $script:playbackRepeatTarget=Get-PlaybackRepeatTarget;$script:playbackIteration=1;$script:playbackLoopBaseMs=0;$maxAt=0;foreach($item in $script:playbackEvents){if([double]$item.At -gt $maxAt){$maxAt=[double]$item.At}};$script:playbackSpanMs=$maxAt
 if($script:duration -le 0){$MacroDuration.Text='  /  ∞ (NO TIME LIMIT)'};$script:inputFailureLogged=$false;$script:inputFailureCount=0;$script:playStartDelayMs=if($waitForTarget){5000}else{0};Write-AppDiagnostic ("playback start source={0} events={1} inputs={2} repeatTarget={3} durationLimit={4} waitForTarget={5} delayMs={6}" -f $script:playbackSourceName,$script:playbackEvents.Count,$inputCount,$script:playbackRepeatTarget,$script:duration,$waitForTarget,$script:playStartDelayMs);$script:playbackIndex=0;$script:playHeld.Clear();$script:playWatch.Restart();$script:state='playing';$script:elapsed=0;$MacroTimer.Text='00:00:00';Update-TimerRing;$MacroStatus.Text=$(if($waitForTarget){'●  SWITCH TO TARGET APP · 5s'}else{'●  PLAYING'});if(!$waitForTarget){$script:timer.Start()};$script:playTimer.Start();Update-RecorderBindings;if($waitForTarget){$script:window.WindowState='Minimized'}
}
function Toggle-MacroPlayback { if($script:state -eq 'playing' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'playing')){Stop-MacroPlayback}else{if($script:state -eq 'recording' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording')){Stop-MacroRecording};Start-MacroPlayback} }
function Toggle-MacroPause {
 if($script:state -eq 'recording' -or $script:state -eq 'playing'){$script:pausedFrom=$script:state;if($script:state -eq 'recording'){$script:recordWatch.Stop()}else{$script:playWatch.Stop();$script:playTimer.Stop()};$script:state='paused';$script:MacroStatus.Text='●  PAUSED';$script:PauseBtn.Content="▶  RESUME`nF9";$script:timer.Stop();return}
 if($script:state -eq 'paused'){$script:state=$script:pausedFrom;if($script:state -eq 'recording'){$script:recordWatch.Start();$script:MacroStatus.Text='●  RECORDING'}else{$script:playWatch.Start();$script:playTimer.Start();$script:MacroStatus.Text='●  PLAYING'};$script:PauseBtn.Content="Ⅱ  PAUSE`nF9";$script:timer.Start()}
}
function Advance-MacroPlayback {
 if($script:state -ne 'playing'){return}
 $now=[int]$script:playWatch.ElapsedMilliseconds-[int]$script:playStartDelayMs;if($now -lt 0){return};if($script:MacroStatus.Text -like '●  SWITCH TO TARGET APP*'){$MacroStatus.Text='●  PLAYING';Write-AppDiagnostic 'target-switch delay finished; macro input playback began';if($script:state -eq 'playing'){$script:timer.Start()}}
 $speed=[math]::Max(0.2,[double]$SpeedSlider.Value)
 while($script:playbackIndex -lt $script:playbackEvents.Count -and ($script:playbackLoopBaseMs+([double]$script:playbackEvents[$script:playbackIndex].At/$speed)) -le $now){Invoke-MacroEvent $script:playbackEvents[$script:playbackIndex];$script:playbackIndex++}
 if($script:playbackIndex -ge $script:playbackEvents.Count){if((Get-LoopAction $script:playbackIteration $script:playbackRepeatTarget) -eq 'Repeat'){$script:playbackIteration++;$script:playbackLoopBaseMs+=[math]::Max(100,($script:playbackSpanMs/$speed)+100);$script:playbackIndex=0;$MacroStatus.Text=('●  PLAYING · LOOP {0}{1}' -f $script:playbackIteration,$(if($script:playbackRepeatTarget -lt 0){' · ∞'}else{" / $($script:playbackRepeatTarget)"}));if(($script:playbackIteration % 10) -eq 0){Write-AppDiagnostic ("playback loop iteration={0} spanMs={1} target={2}" -f $script:playbackIteration,$script:playbackSpanMs,$script:playbackRepeatTarget)}}else{Stop-MacroPlayback 'pass-complete'}}
}
function Invoke-GlobalHotkey([int]$id) {
 if($script:rebindTarget){return}
 $triggerVk=0;switch($id){101{$triggerVk=Get-VirtualKeyCode $StartKeyBox.Text}102{$triggerVk=Get-VirtualKeyCode $StopKeyBox.Text}201{$triggerVk=Get-VirtualKeyCode $RecordKey.Text}202{$triggerVk=Get-VirtualKeyCode $PlaybackKey.Text}203{$triggerVk=Get-VirtualKeyCode $AbortKey.Text}204{$triggerVk=Get-VirtualKeyCode 'F9'}};$debounceKey=if($triggerVk -gt 0){"VK:$triggerVk"}else{"ID:$id"}
 $now=[DateTime]::UtcNow.Ticks;$last=0L;if($script:lastHotkeyAction.ContainsKey($debounceKey)){$last=[long]$script:lastHotkeyAction[$debounceKey]};if(($now-$last) -lt [TimeSpan]::FromMilliseconds(90).Ticks){return};$script:lastHotkeyAction[$debounceKey]=$now
 Write-AppDiagnostic ("hotkey action id={0} mode={1} state={2}" -f $id,$script:mode,$script:state)
 if($id -eq 101 -and $script:mode -eq 'clicker' -and $script:state -ne 'clicking'){Start-ClickerRun;return}
 if($id -eq 102 -and $script:mode -eq 'clicker' -and $script:state -eq 'clicking'){Stop-ClickerRun;return}
 if($script:mode -ne 'macro'){return}
 $recordVk=Get-VirtualKeyCode $RecordKey.Text;$playVk=Get-VirtualKeyCode $PlaybackKey.Text;$abortVk=Get-VirtualKeyCode $AbortKey.Text
 if($id -eq 204 -and $recordVk -ne 0x78 -and $playVk -ne 0x78 -and $abortVk -ne 0x78){Toggle-MacroPause;return}
 if($id -eq 201 -and $recordVk -gt 0 -and $recordVk -ne $playVk -and $recordVk -ne $abortVk){Toggle-MacroRecord;return}
 if($id -eq 202 -and $playVk -gt 0 -and $playVk -ne $recordVk -and $playVk -ne $abortVk){Toggle-MacroPlayback;return}
 if($id -eq 203 -and $abortVk -gt 0 -and $abortVk -ne $recordVk -and $abortVk -ne $playVk){if($script:state -eq 'recording' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording')){Stop-MacroRecording}elseif($script:state -eq 'playing' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'playing')){Stop-MacroPlayback}}
}
function Handle-ObservedInput([int]$kind,[int]$code,[bool]$down) {
 $newPress=$false;if($kind -eq 100){if($down){$newPress=$script:hotkeyDown.Add($code)}else{[void]$script:hotkeyDown.Remove($code)}}
 if($kind -eq 100 -and $down -and $newPress -and !$script:rebindTarget){
  if($script:mode -eq 'macro'){$recordVk=Get-VirtualKeyCode $RecordKey.Text;$playVk=Get-VirtualKeyCode $PlaybackKey.Text;$abortVk=Get-VirtualKeyCode $AbortKey.Text;$pauseVk=Get-VirtualKeyCode 'F9';if($code -eq $recordVk -and $recordVk -gt 0 -and $recordVk -ne $playVk -and $recordVk -ne $abortVk){Invoke-GlobalHotkey 201;return};if($code -eq $playVk -and $playVk -gt 0 -and $playVk -ne $recordVk -and $playVk -ne $abortVk){Invoke-GlobalHotkey 202;return};if($code -eq $abortVk -and $abortVk -gt 0 -and $abortVk -ne $recordVk -and $abortVk -ne $playVk){Invoke-GlobalHotkey 203;return};if($code -eq $pauseVk -and $pauseVk -ne $recordVk -and $pauseVk -ne $playVk -and $pauseVk -ne $abortVk){Invoke-GlobalHotkey 204;return}}
  elseif($script:mode -eq 'clicker'){$startVk=Get-VirtualKeyCode $StartKeyBox.Text;$stopVk=Get-VirtualKeyCode $StopKeyBox.Text;if($script:state -eq 'clicking' -and $code -eq $stopVk -and $stopVk -gt 0){Invoke-GlobalHotkey 102;return};if($script:state -ne 'clicking' -and $code -eq $startVk -and $startVk -gt 0){Invoke-GlobalHotkey 101;return}}
 }
 if($script:hotkeySource -and ![MacroMasterInput]::IsExternalForeground($script:hotkeySource.Handle)){return}
 if($script:mode -eq 'macro' -and $down){if($kind -eq 100){Show-RecorderInput 100 $code}else{Show-RecorderInput $kind $code}}
 if($script:state -ne 'recording'){return}
 if($kind -eq 100 -and $code -in @((Get-VirtualKeyCode $RecordKey.Text),(Get-VirtualKeyCode $PlaybackKey.Text),(Get-VirtualKeyCode $AbortKey.Text))){return}
 if($kind -eq 100 -and !$RecordKeyboard.IsChecked){return};if($kind -ne 100 -and !$RecordClicksScrolls.IsChecked){return}
 $at=[int]$script:recordWatch.ElapsedMilliseconds
 if($kind -eq 6){[void]$script:recordedEvents.Add([pscustomobject]@{At=$at;Kind=6;Code=$code;Down=$true});Update-RecordingCount;return}
 $id="$kind`:$code"
 if($down){if($script:recordedDown.Add($id)){[void]$script:recordedEvents.Add([pscustomobject]@{At=$at;Kind=$kind;Code=$code;Down=$true});Update-RecordingCount}}
 elseif($script:recordedDown.Remove($id)){[void]$script:recordedEvents.Add([pscustomobject]@{At=$at;Kind=$kind;Code=$code;Down=$false});Update-RecordingCount}
}
function Handle-ObservedMove([int]$x,[int]$y) {
 if($script:state -ne 'recording' -or !$RecordMouseMovement.IsChecked){return}
 $at=[int]$script:recordWatch.ElapsedMilliseconds;if(($at-$script:lastMoveAt) -lt 30){return};$script:lastMoveAt=$at
 [void]$script:recordedEvents.Add([pscustomobject]@{At=$at;Kind=7;Code=0;Down=$true;X=$x;Y=$y});Update-RecordingCount
}
function Poll-DesktopInput {
 if($script:hookReady){return}
 if(!$script:hotkeySource -or $script:mode -ne 'macro'){$script:pollDown.Clear();$script:lastPollX=[int]::MinValue;$script:lastPollY=[int]::MinValue;return}
 if(![MacroMasterInput]::IsExternalForeground($script:hotkeySource.Handle)){$script:pollDown.Clear();$script:lastPollX=[int]::MinValue;$script:lastPollY=[int]::MinValue;return}
 foreach($vk in $script:pollKeys){$id="100`:$vk";$down=[MacroMasterInput]::IsKeyDown([int]$vk);if($down -and $script:pollDown.Add($id)){Handle-ObservedInput 100 ([int]$vk) $true}elseif(!$down -and $script:pollDown.Remove($id)){Handle-ObservedInput 100 ([int]$vk) $false}}
 foreach($mouse in @(@(1,1),@(2,2),@(3,4),@(4,5),@(5,6))){$kind=[int]$mouse[0];$vk=[int]$mouse[1];$id="${kind}:0";$down=[MacroMasterInput]::IsKeyDown($vk);if($down -and $script:pollDown.Add($id)){Handle-ObservedInput $kind 0 $true}elseif(!$down -and $script:pollDown.Remove($id)){Handle-ObservedInput $kind 0 $false}}
 $x=0;$y=0;if([MacroMasterInput]::GetCursorPosition([ref]$x,[ref]$y) -and ($x -ne $script:lastPollX -or $y -ne $script:lastPollY)){$script:lastPollX=$x;$script:lastPollY=$y;Handle-ObservedMove $x $y}
}
function Capture-Hotkey($sender,$e) {
 if($e.Key -in @('LeftCtrl','RightCtrl','LeftAlt','RightAlt','LeftShift','RightShift','LWin','RWin')){return}
 $label=Get-KeyLabel $e.Key
 if($label){$sender.Text=$label;$sender.SelectAll();$script:rebindTarget=$null;Register-GlobalHotkeys;$e.Handled=$true}
}
function Apply-VisualKey([string]$key) {
 if($script:rebindTarget){$script:rebindTarget.Text=(Normalize-Hotkey $key);$script:rebindTarget.SelectAll();$script:rebindTarget=$null;Register-GlobalHotkeys;return $true}
 return $false
}
function Get-KeyText($button) { if($button.Content -is [Windows.Controls.TextBlock]){return [string]$button.Content.Text};return [string]$button.Content }
function Set-KeyTextColor($button,[string]$color) { if($button.Content -is [Windows.Controls.TextBlock]){$button.Content.Foreground=ConvertTo-Brush $color} }
function Reset-RecorderInputHighlight {
 Update-RecorderBindings
 $MouseLeftVisual.Background=ConvertTo-Brush 'Transparent';$MouseRightVisual.Background=ConvertTo-Brush 'Transparent'
 $MouseScrollTrack.Background=ConvertTo-Brush $(if($script:dark){'#0B1420'}else{'#C6D2E0'})
 foreach($side in @($MouseSide4,$MouseSide5)){$side.Background=ConvertTo-Brush $(if($script:dark){'#34465C'}else{'#C6D2E0'})}
}
function Show-RecorderInput([int]$kind,[int]$code) {
 if($script:mode -ne 'macro'){return}
 Reset-RecorderInputHighlight
 if($kind -eq 100){
  $key=Get-KeyLabel ([Windows.Input.KeyInterop]::KeyFromVirtualKey($code))
  switch($key){'LEFT'{$key='←'}'RIGHT'{$key='→'}'UP'{$key='↑'}'DOWN'{$key='↓'}}
  foreach($row in $KeyPanel.Children){foreach($button in $row.Children){if((Normalize-Hotkey (Get-KeyText $button)) -eq (Normalize-Hotkey $key)){$button.Background=ConvertTo-Brush '#FFD12F';$button.Foreground=ConvertTo-Brush '#000000';$button.BorderBrush=ConvertTo-Brush '#FFE477';Set-KeyTextColor $button '#000000'}}}
  $script:inputVisualTimer.Stop();$script:inputVisualTimer.Start();return
 }
 switch($kind){1{$MouseLeftVisual.Background=ConvertTo-Brush '#FFD12F'}2{$MouseRightVisual.Background=ConvertTo-Brush '#FFD12F'}3{$MouseScrollTrack.Background=ConvertTo-Brush '#FFD12F'}4{$MouseSide4.Background=ConvertTo-Brush '#FFD12F'}5{$MouseSide5.Background=ConvertTo-Brush '#FFD12F'}6{$MouseScrollTrack.Background=ConvertTo-Brush '#FFD12F'}}
 $script:inputVisualTimer.Stop();$script:inputVisualTimer.Start()
}
$script:inputVisualTimer=New-Object Windows.Threading.DispatcherTimer;$script:inputVisualTimer.Interval=[TimeSpan]::FromMilliseconds(700);$script:inputVisualTimer.Add_Tick({$script:inputVisualTimer.Stop();Reset-RecorderInputHighlight})
function Update-RecorderBindings {
 $record=Normalize-Hotkey $RecordKey.Text;$play=Normalize-Hotkey $PlaybackKey.Text;$abort=Normalize-Hotkey $AbortKey.Text
 $RecordBadge.Text="RECORD: $record";$PlaybackBadge.Text="PLAY: $play";$AbortBadge.Text="$abort · ABORT"
 if($script:state -eq 'recording'){$RecordBtn.Content="■  STOP RECORDING`n$record"}else{$RecordBtn.Content="●  RECORD`n$record"}
 if($script:state -eq 'playing'){$PlayBtn.Content="■  STOP PLAYBACK`n$play"}else{$PlayBtn.Content="▶  PLAY / STOP`n$play"}
 $ForceBtn.Content="■  FORCE STOP ($abort)`n$abort"
 foreach($row in $KeyPanel.Children){foreach($button in $row.Children){$key=Normalize-Hotkey (Get-KeyText $button);$button.Background=if($script:dark){'#263448'}else{'#E8EEF6'};$button.Foreground=if($script:dark){'#EDF4FF'}else{'#000000'};$button.BorderBrush=if($script:dark){'#465A73'}else{'#8998AA'};if($key -eq $record -or $key -eq $play){if($script:dark){$button.Background='#17603C';$button.Foreground='#E6FFF1';$button.BorderBrush='#39C985'}else{$button.Background='#C8EED8';$button.Foreground='#000000';$button.BorderBrush='#58B87E'}}elseif($key -eq $abort){if($script:dark){$button.Background='#6B2532';$button.Foreground='#FFE8EB';$button.BorderBrush='#E25B6A'}else{$button.Background='#FFD5D9';$button.Foreground='#000000';$button.BorderBrush='#D76B78'}};Set-KeyTextColor $button ([string]$button.Foreground)}}
}
function Update-ClickerBindings {
 $start=Normalize-Hotkey $StartKeyBox.Text;$stop=Normalize-Hotkey $StopKeyBox.Text
 if($script:state -eq 'clicking'){$StartClickBtn.Content="●  RUNNING`n$start"}else{$StartClickBtn.Content="▶  START`n$start"}
 $StopClickBtn.Content="■  STOP`n$stop";$StartHint.Text="Press $start to start";$StopHint.Text="Press $stop to stop · pointer position is the target";Register-GlobalHotkeys
}
function Set-Theme([bool]$useDark) {
 $script:dark=$useDark
 if($useDark){$bg='#07111F';$fg='#EDF4FF';$card='#111C2B';$edge='#314258';$bar='#1A293B';$barEdge='#3A4D63';$muted='#9AABC1'}else{$bg='#EAF0F7';$fg='#000000';$card='#FFFFFF';$edge='#CCD7E3';$bar='#F4F7FB';$barEdge='#CDD8E5';$muted='#000000'}
 $window.Background=ConvertTo-Brush $bg;$window.Foreground=ConvertTo-Brush $fg;$TitleBar.Background=ConvertTo-Brush $bar;$TitleBar.BorderBrush=ConvertTo-Brush $barEdge
 $window.Resources['Card']=ConvertTo-Brush $card;$window.Resources['Edge']=ConvertTo-Brush $edge
 $ManualDurationGroup.Background=ConvertTo-Brush $(if($useDark){'#202F42'}else{'#FFFFFF'});$ManualDurationGroup.BorderBrush=ConvertTo-Brush $(if($useDark){'#465A73'}else{'#B9C7D6'})
 $stack=New-Object 'System.Collections.Generic.Stack[object]';$stack.Push($window)
 while($stack.Count -gt 0){$element=$stack.Pop();$count=[Windows.Media.VisualTreeHelper]::GetChildrenCount($element);for($i=0;$i -lt $count;$i++){$stack.Push([Windows.Media.VisualTreeHelper]::GetChild($element,$i))}
  if($element -is [Windows.Controls.TextBlock]){$element.Foreground=ConvertTo-Brush $fg}
  elseif($element -is [Windows.Controls.TextBox]){if($element.Tag -eq 'timer-segment'){$element.Background=ConvertTo-Brush 'Transparent';$element.BorderBrush=ConvertTo-Brush 'Transparent'}else{$element.Background=ConvertTo-Brush $(if($useDark){'#202F42'}else{'#FFFFFF'});$element.BorderBrush=ConvertTo-Brush $(if($useDark){'#465A73'}else{'#B9C7D6'})};$element.Foreground=ConvertTo-Brush $fg}
  elseif($element -is [Windows.Controls.CheckBox] -or $element -is [Windows.Controls.RadioButton]){$element.Foreground=ConvertTo-Brush $fg}
  elseif($element -is [Windows.Controls.Button]){
   if($element.Tag -eq 'virtual-key'){$element.Background=ConvertTo-Brush '#E8EEF6';$element.Foreground=ConvertTo-Brush '#000000';$element.BorderBrush=ConvertTo-Brush '#8998AA'}
   elseif($element.Name -eq 'RecordBtn'){$element.Background=ConvertTo-Brush $(if($useDark){'#552431'}else{'#F2C2CB'});$element.BorderBrush=ConvertTo-Brush $(if($useDark){'#B24858'}else{'#D77A88'});$element.Foreground=ConvertTo-Brush $fg}
   elseif($element.Name -eq 'PlayBtn' -or $element.Name -eq 'StartClickBtn'){$element.Background=ConvertTo-Brush $(if($useDark){'#087342'}else{'#A9E8C4'});$element.BorderBrush=ConvertTo-Brush $(if($useDark){'#26C97B'}else{'#58B87E'});$element.Foreground=ConvertTo-Brush $fg}
   elseif($element.Name -eq 'ForceBtn' -or $element.Name -eq 'StopClickBtn' -or $element.Name -eq 'CloseBtn'){$element.Background=ConvertTo-Brush $(if($useDark){'#A92C3E'}else{'#F3A9B3'});$element.BorderBrush=ConvertTo-Brush $(if($useDark){'#ED5263'}else{'#D76B78'});$element.Foreground=ConvertTo-Brush $fg}
   elseif($element.Name -eq 'PauseBtn'){$element.Background=ConvertTo-Brush $(if($useDark){'#405064'}else{'#D5DFE9'});$element.BorderBrush=ConvertTo-Brush $(if($useDark){'#708198'}else{'#B8C5D4'});$element.Foreground=ConvertTo-Brush $fg}
   elseif($element.Name -eq 'SaveBtn'){$element.Background=ConvertTo-Brush $(if($useDark){'#1D5D9B'}else{'#B5D9FA'});$element.BorderBrush=ConvertTo-Brush $(if($useDark){'#328BD6'}else{'#78AEE8'});$element.Foreground=ConvertTo-Brush $fg}
   else{$element.Background=ConvertTo-Brush $(if($useDark){'#263448'}else{'#E6EDF5'});$element.BorderBrush=ConvertTo-Brush $(if($useDark){'#465A73'}else{'#C5D0DD'});$element.Foreground=ConvertTo-Brush $fg}
  }
 }
 $RecordBadgeBorder.Background=ConvertTo-Brush $(if($useDark){'#163A2D'}else{'#C8EED8'});$RecordBadgeBorder.BorderBrush=ConvertTo-Brush $(if($useDark){'#2AA56A'}else{'#58B87E'})
 $PlaybackBadgeBorder.Background=ConvertTo-Brush $(if($useDark){'#163A2D'}else{'#C8EED8'});$PlaybackBadgeBorder.BorderBrush=ConvertTo-Brush $(if($useDark){'#2AA56A'}else{'#58B87E'})
 $AbortBadgeBorder.Background=ConvertTo-Brush $(if($useDark){'#48212A'}else{'#FFD5D9'});$AbortBadgeBorder.BorderBrush=ConvertTo-Brush $(if($useDark){'#B94858'}else{'#D76B78'})
 $ReadyBadgeBorder.Background=ConvertTo-Brush $(if($useDark){'#103C2E'}else{'#C8EED8'});$ReadyBadgeBorder.BorderBrush=ConvertTo-Brush $(if($useDark){'#1D9661'}else{'#58B87E'});$ReadyBadge.Foreground=ConvertTo-Brush $(if($useDark){'#70EFAE'}else{'#000000'})
 $MacroStatus.Foreground=ConvertTo-Brush '#52D896';$ClickIdle.Foreground=ConvertTo-Brush '#52D896'
 $MouseBody.Background=ConvertTo-Brush $(if($useDark){'#202C3B'}else{'#E3EAF2'});$MouseBody.BorderBrush=ConvertTo-Brush $(if($useDark){'#788AA1'}else{'#9AAABD'})
 $MouseLeftVisual.Background=ConvertTo-Brush 'Transparent';$MouseRightVisual.Background=ConvertTo-Brush 'Transparent'
 $MouseScrollTrack.Background=ConvertTo-Brush $(if($useDark){'#0B1420'}else{'#C6D2E0'});$MouseScrollTrack.BorderBrush=ConvertTo-Brush $(if($useDark){'#8294AB'}else{'#8798AE'})
 foreach($side in @($MouseSide4,$MouseSide5)){$side.Background=ConvertTo-Brush $(if($useDark){'#34465C'}else{'#C6D2E0'});$side.BorderBrush=ConvertTo-Brush $(if($useDark){'#8798AE'}else{'#9AAABD'})}
 foreach($row in $SpamKeys.Children){foreach($button in $row.Children){if($script:selectedKeys.Contains((Get-KeyText $button))){$button.Background=ConvertTo-Brush '#FFD12F';$button.Foreground=ConvertTo-Brush '#000000';$button.BorderBrush=ConvertTo-Brush '#FFE477';Set-KeyTextColor $button '#000000'}else{$button.Background=ConvertTo-Brush $(if($useDark){'#263448'}else{'#E6EDF5'});$button.Foreground=ConvertTo-Brush $(if($useDark){'#EDF4FF'}else{'#000000'});$button.BorderBrush=ConvertTo-Brush $(if($useDark){'#465A73'}else{'#C5D0DD'});Set-KeyTextColor $button ([string]$button.Foreground)}}}
 foreach($button in @($LeftMouse,$RightMouse,$MiddleMouse,$WheelMouse,$Side4Mouse,$Side5Mouse)){if($script:selectedKeys.Contains([string]$button.Content)){$button.Background=ConvertTo-Brush '#FFD12F';$button.Foreground=ConvertTo-Brush '#000000';$button.BorderBrush=ConvertTo-Brush '#FFE477'}else{$button.Background=ConvertTo-Brush $(if($useDark){'#263448'}else{'#E6EDF5'});$button.Foreground=ConvertTo-Brush $(if($useDark){'#EDF4FF'}else{'#000000'});$button.BorderBrush=ConvertTo-Brush $(if($useDark){'#465A73'}else{'#C5D0DD'})}}
 Update-RecorderBindings
 $ThemeBtn.Content=if($useDark){'THEME:  ☀ Light  |  ☾ DARK ✓'}else{'THEME:  ☀ LIGHT ✓  |  ☾ Dark'};$ThemeBtn.Background=ConvertTo-Brush 'Transparent';$ThemeBtn.BorderBrush=ConvertTo-Brush 'Transparent';$ThemeBtn.Foreground=ConvertTo-Brush $fg;Set-Mode $script:mode;Save-HotkeySettings
}
function Reset-AppState {
 if($script:state -eq 'recording'){Stop-MacroRecording}elseif($script:state -eq 'playing'){Stop-MacroPlayback}elseif($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording'){$script:state='recording';Stop-MacroRecording}elseif($script:state -eq 'paused' -and $script:pausedFrom -eq 'playing'){$script:state='playing';Stop-MacroPlayback}
 $script:timer.Stop();$script:clickTimer.Stop();$script:inputVisualTimer.Stop()
 $script:state='idle';$script:elapsed=0;$script:clickElapsed=0;$script:duration=3600;$script:clickDurationSec=0;$script:sequenceIndex=0
 $MacroTimer.Text='00:00:00';$MacroDuration.Text='  /  01:00:00';$NoLimitBtn.Content='No Limit';Update-TimerRing;$MacroStatus.Text='●  IDLE / READY';$ClickStatus.Text='READY';$ClickIdle.Text='●  IDLE / READY'
 $MacroHours.Text='01';$MacroMinutes.Text='00';$MacroSeconds.Text='00'
 $RecordKey.Text='F6';$PlaybackKey.Text='F8';$AbortKey.Text='ESC';$StartKeyBox.Text='F6';$StopKeyBox.Text='ESC'
 $SpeedSlider.Value=1;$LoopInf.IsChecked=$true;$LoopCount.IsChecked=$false;$LoopCountBox.Text='1';$RecordMouseMovement.IsChecked=$true;$RecordClicksScrolls.IsChecked=$true;$RecordKeyboard.IsChecked=$true;Update-LoopControls
 $CpsSlider.Value=10;$CpsBox.Text='10';$TurboCheck.IsChecked=$false;$UnlimitedRadio.IsChecked=$true;$TimerRadio.IsChecked=$false;$HoursBox.Text='00';$MinutesBox.Text='10';$SecondsBox.Text='00';$SimRadio.IsChecked=$true;$SeqRadio.IsChecked=$false
 $script:selectedKeys.Clear();$script:selectedKeyOrder.Clear();$SelectedSummary.Text='Selected: none'
 $script:recordedEvents.Clear();$script:recordedDown.Clear();$script:playbackEvents=@();$script:playbackSourceName='';$script:playHeld.Clear();$script:playTimer.Stop();$script:recordWatch.Stop();$script:playWatch.Stop()
 $RecordBtn.Content="●  RECORD`nF6";$PlayBtn.Content="▶  PLAY / STOP`nF8";$PauseBtn.Content="Ⅱ  PAUSE`nF9";$ForceBtn.Content="■  FORCE STOP (ESC)`nEsc"
 $StartClickBtn.IsEnabled=$true;$StopClickBtn.IsEnabled=$true;$script:dark=$true
 Update-ClickRate;Update-RecorderBindings;Update-ClickerBindings;Set-Theme $true
}
function Save-HotkeySettings {try{$data=[ordered]@{Record=$RecordKey.Text;Playback=$PlaybackKey.Text;Abort=$AbortKey.Text;Start=$StartKeyBox.Text;Stop=$StopKeyBox.Text;Theme=$(if($script:dark){'Dark'}else{'Light'});Duration=[int]$script:duration};Write-JsonAtomically $data $script:settingsPath}catch{Write-AppDiagnostic ("settings save failed error={0}" -f $_.Exception.Message)}}
$RecordKey.Add_TextChanged({Update-RecorderBindings;Register-GlobalHotkeys;Save-HotkeySettings});$PlaybackKey.Add_TextChanged({Update-RecorderBindings;Register-GlobalHotkeys;Save-HotkeySettings});$AbortKey.Add_TextChanged({Update-RecorderBindings;Register-GlobalHotkeys;Save-HotkeySettings})
$StartKeyBox.Add_TextChanged({Update-ClickerBindings;Save-HotkeySettings});$StopKeyBox.Add_TextChanged({Update-ClickerBindings;Save-HotkeySettings})
foreach($field in @($RecordKey,$PlaybackKey,$AbortKey,$StartKeyBox,$StopKeyBox)){$field.Add_GotKeyboardFocus({param($sender,$e)$script:rebindTarget=$sender;Register-GlobalHotkeys});$field.Add_LostKeyboardFocus({param($sender,$e)if(!$e.NewFocus -or $e.NewFocus.Tag -ne 'virtual-key'){$script:rebindTarget=$null;Register-GlobalHotkeys}});$field.Add_PreviewKeyDown({param($sender,$e)Capture-Hotkey $sender $e})}
Update-LoopControls;Update-RecorderBindings;Update-ClickerBindings
$savedMacrosFolder=Join-Path (Split-Path $script:settingsPath -Parent) 'Macros'
if(Test-Path -LiteralPath $savedMacrosFolder){foreach($file in (Get-ChildItem -LiteralPath $savedMacrosFolder -Filter '*.json' -File -ErrorAction Stop | Sort-Object LastWriteTime)){try{$saved=Import-MacroRecord $file.FullName;$savedInputs=@($saved.Events|Where-Object{[int]$_.Kind -ne 8});if($savedInputs.Count -gt 0){Add-SavedMacro $saved.Name $saved.Duration $saved.Events $file.FullName}else{Write-AppDiagnostic ("saved macro skipped path={0} reason=no-inputs" -f $file.FullName)}}catch{Write-AppDiagnostic ("saved macro load failed path={0} error={1}" -f $file.FullName,$_.Exception.Message)}}}
$window.Add_SourceInitialized({$helper=New-Object System.Windows.Interop.WindowInteropHelper -ArgumentList $window;$script:hotkeySource=[System.Windows.Interop.HwndSource]::FromHwnd($helper.Handle);$hook={param($hwnd,$msg,$wParam,$lParam,[ref]$handled)if($msg -eq 0x0312){$id=$wParam.ToInt32();Invoke-GlobalHotkey $id;$handled.Value=$true}elseif($msg -eq 0x8001){Handle-ObservedInput 100 $wParam.ToInt32() ($lParam.ToInt32() -eq 1);$handled.Value=$true}elseif($msg -eq 0x8002){$kind=$wParam.ToInt32();if($kind -eq 6){Handle-ObservedInput 6 $lParam.ToInt32() $true}else{Handle-ObservedInput $kind 0 ($lParam.ToInt32() -eq 1)};$handled.Value=$true}elseif($msg -eq 0x8003){Handle-ObservedMove $wParam.ToInt32() $lParam.ToInt32();$handled.Value=$true};return [IntPtr]::Zero}.GetNewClosure();$script:hotkeyHook=[System.Windows.Interop.HwndSourceHook]$hook;$script:hotkeySource.AddHook($script:hotkeyHook);$script:hookReady=[MacroMasterInput]::StartVisualHooks($script:hotkeySource.Handle);Write-AppDiagnostic ("startup hookReady={0} mode={1}" -f $script:hookReady,$script:mode);if(-not $script:hookReady){$script:inputPollTimer.Start()};Register-GlobalHotkeys})
$window.Add_Loaded({Set-Theme $script:dark})
$window.Add_StateChanged({if($window.WindowState -eq 'Minimized'){$script:rebindTarget=$null;Register-GlobalHotkeys}})
$window.Add_Closing({if($script:state -eq 'recording' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'recording')){Stop-MacroRecording};if($script:state -eq 'playing' -or ($script:state -eq 'paused' -and $script:pausedFrom -eq 'playing')){Stop-MacroPlayback 'window-close'};if($script:state -eq 'clicking'){Stop-ClickerRun};$script:playTimer.Stop();$script:clickTimer.Stop();$script:timer.Stop()})
$window.Add_Closed({$script:clickTimer.Stop();$script:timer.Stop();$script:inputVisualTimer.Stop();$script:inputPollTimer.Stop();[MacroMasterInput]::StopVisualHooks();if($script:hotkeySource){foreach($id in @(101,102,201,202,203,204)){[void][MacroMasterInput]::UnregisterHotKey($script:hotkeySource.Handle,$id)}};if($script:appMutex){$script:appMutex.Dispose();$script:appMutex=$null}})
$window.ShowDialog() | Out-Null
