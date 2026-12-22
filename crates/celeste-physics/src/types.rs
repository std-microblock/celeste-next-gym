use serde::{Deserialize, Serialize};

use crate::Rect;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum PlayerState {
    #[default]
    Normal = 0,
    Climb = 1,
    Dash = 2,
    Swim = 3,
    Boost = 4,
    RedDash = 5,
    HitSquash = 6,
    Launch = 7,
    Pickup = 8,
    DreamDash = 9,
    SummitLaunch = 10,
    Dummy = 11,
    IntroWalk = 12,
    IntroJump = 13,
    IntroRespawn = 14,
    IntroWakeUp = 15,
    BirdDashTutorial = 16,
    Frozen = 17,
    ReflectionFall = 18,
    StarFly = 19,
    TempleFall = 20,
    CassetteFly = 21,
    Attract = 22,
    IntroMoonJump = 23,
    FlingBird = 24,
    IntroThinkForABit = 25,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[repr(C)]
pub struct InputState {
    pub move_x: i8,
    pub move_y: i8,
    /// Exact `Celeste.Input.Feather.Value` (`Celeste/Input.cs:151`,
    /// `Monocle/VirtualJoystick.cs:71-233`): the raw virtual-joystick vector,
    /// NOT normalised. Keyboard diagonals are (+-1, +-1) with length sqrt(2),
    /// and the analog stick keeps its analog magnitude/direction. Zero falls
    /// back to the digital `(move_x, move_y)` vector so portable scenarios
    /// that only set the axis inputs behave as before.
    #[serde(default)]
    pub feather: Vec2,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub dash_pressed: bool,
    #[serde(default)]
    pub crouch_dash_pressed: bool,
    /// `Input.GliderMoveY` (`Input.cs`): the same Up/Down bindings with a lower
    /// analog threshold, so it can differ from `MoveY` on an analog stick. The
    /// harness exports it separately as `gly`; `None` falls back to `move_y`
    /// for portable scenarios that do not model the threshold difference.
    #[serde(default)]
    pub glider_move_y: Option<i8>,
    pub grab_held: bool,
    #[serde(default)]
    pub talk_pressed: bool,
    /// `StudioCommunication.Actions.Start` (bit 10) press edge: the pause button.
    /// `Level.Update` opens the pause `TextMenu` when `CanPause && Input.Pause.Pressed`
    /// (`Level.cs:1796-1805`), before `base.Update()` runs, so the Start frame itself
    /// and every following paused frame skip `Player.Update`. Portable scenarios
    /// leave this false and never enter the pause menu.
    #[serde(default)]
    pub start_pressed: bool,
    /// `Session.Deaths` (`Celeste/Session.cs`, exported as the trace row's `deaths`)
    /// incremented on this row. The pause menu's `Retry` button calls
    /// `player.Die(Vector2.Zero, evenIfInvincible: true)` (`Level.cs:2188`) which
    /// registers a death; the cutscene-skip / Resume buttons do not. The replay uses
    /// the exported counter as the evidence that the confirmed menu item was Retry
    /// instead of guessing the pause menu's item layout (`InCutscene`, AssistMode,
    /// VariantMode, ... are not trace fields). Portable scenarios leave it false.
    #[serde(default)]
    pub session_death_registered: bool,
    /// `Input.MenuConfirm.Pressed` from the TAS `Confirm` action (`StudioCommunication.Actions`
    /// bit 14, the text-file `O` key). The TAS feeds `J` to both `Jump` and `Confirm`
    /// (`InputHelper.cs`: `BindingHelper.JumpAndConfirm`) and `O` only to the Confirm binding, so
    /// a pause-menu confirm can arrive through either `jump_pressed` or this edge.
    #[serde(default)]
    pub menu_confirm_pressed: bool,
    /// Exact `Engine.DeltaTime` bits captured from a real Everest frame. This
    /// is diagnostic replay data only, so portable scenario inputs omit it.
    #[serde(skip)]
    pub frame_delta_time_bits: Option<u32>,
    /// The `*_pressed` flags above are `Monocle.VirtualButton.Pressed`
    /// (`VirtualButton.cs:43-65`) - a *buffered* level, already zeroed wherever the
    /// game called `ConsumeBuffer`/`ConsumePress` - rather than a raw
    /// `Binding.Pressed` edge. The TAS fidelity harness exports exactly that level,
    /// so it sets this to stop `Simulator::step` from running the same press
    /// through a second `VirtualButton` buffer. Portable scenario inputs leave it
    /// false and keep the buffered-edge model.
    #[serde(default)]
    pub presses_are_effective: bool,
}

impl InputState {
    pub fn normalized(mut self) -> Self {
        self.move_x = self.move_x.clamp(-1, 1);
        self.move_y = self.move_y.clamp(-1, 1);
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ZipMoverSnapshot {
    /// Source coroutine phase: waiting, start delay, outbound, target delay,
    /// return, or start delay.
    pub phase: u8,
    /// Coroutine float-yield timer. Like Monocle.Coroutine, a frame that
    /// crosses zero only resumes the iterator on the following update.
    pub wait_timer: f32,
    /// Current outbound/return interpolation cursor before Ease.SineIn.
    pub at: f32,
    /// Integer Platform.Position used for collision and carrying.
    pub position: Vec2,
    /// Platform movementCounter retained by MoveTo across frames.
    pub remainder: Vec2,
    /// Platform.LiftSpeed components last written by MoveToX/MoveToY.
    pub lift_speed: Vec2,
    /// Original entity position captured before the runtime map is moved.
    pub start: Vec2,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BounceBlockSnapshot {
    /// Waiting, winding up, bouncing, bounce end, or broken.
    pub phase: u8,
    pub move_speed: f32,
    pub bounce_dir: Vec2,
    pub bounce_lift: Vec2,
    pub bounce_end_timer: f32,
    pub respawn_timer: f32,
    pub position: Vec2,
    pub remainder: Vec2,
    pub lift_speed: Vec2,
    pub start: Vec2,
    /// Alarm delay between the body becoming collidable again and its
    /// attached StaticMovers being enabled.
    pub reform_timer: f32,
    pub static_movers_enabled: bool,
    pub attached_spike_index: Option<u16>,
    pub attached_spike_position: Vec2,
    /// `BounceBlock.iceMode` (`BounceBlock.cs:159`): Cold core mode makes the
    /// block wind up straight down by 16 px with speed 35*0.333 and break
    /// instead of bouncing.
    #[serde(default)]
    pub ice_mode: bool,
    /// `BounceBlock.iceModeNext` (`:160`): written by the CoreModeListener
    /// (`:247-250`) and latched by `CheckModeChange` (`:252-259`).
    #[serde(default)]
    pub ice_mode_next: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MoveBlockSnapshot {
    /// Idling, activation delay, moving, break delay, hidden, or reforming.
    pub phase: u8,
    pub wait_timer: f32,
    pub speed: f32,
    pub angle: f32,
    pub crash_timer: f32,
    pub crash_reset_timer: f32,
    pub no_steer_timer: f32,
    pub position: Vec2,
    pub remainder: Vec2,
    pub lift_speed: Vec2,
    pub start: Vec2,
    pub visible: bool,
    pub static_movers_enabled: bool,
    /// `MoveBlock.triggered` (`MoveBlock.cs:282`, set by `OnStaticMoverTrigger`
    /// `:628-631`): a spring bounce on the block starts its controller exactly
    /// like a rider does (`:368-377`).
    pub triggered: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TheoCrystalSnapshot {
    /// Actor.Position: bottom-center of the 8x10 body collider.
    pub position: Vec2,
    pub speed: Vec2,
    pub remainder: Vec2,
    pub held: bool,
    pub cannot_hold_timer: f32,
    pub gravity_timer: f32,
    /// `TheoCrystal.noGravityTimer` (`TheoCrystal.cs:29`): set by `OnRelease`
    /// (0.1 s) and `HitSpring`. It is only decremented inside the airborne
    /// `Hold.ShouldHaveGravity` branch, i.e. after `Holdable.gravityTimer`
    /// has already expired, so the two timers run back to back.
    pub no_gravity_timer: f32,
    /// TheoCrystal.Die disables pushing and kills the player after failed squish escape.
    pub dead: bool,
    /// `TheoCrystal.Update`: `RemoveSelf()` when the thrown crystal passes the
    /// room's right bound (`TheoCrystal.cs:176-183`). A removed crystal is no
    /// longer returned by `Tracker.GetEntity<TheoCrystal>()`.
    pub removed: bool,
    /// `Actor.currentLiftSpeed` / `lastLiftSpeed` / `liftSpeedTimer`
    /// (`Actor.cs:20-50,169-177`). A moving `Solid`/`JumpThru` that carries or
    /// pushes the crystal assigns `LiftSpeed`; `TheoCrystal.Update` reads it in
    /// its grounded branch (`TheoCrystal.cs:127-149`).
    pub current_lift_speed: Vec2,
    pub last_lift_speed: Vec2,
    pub lift_speed_timer: f32,
    /// `TheoCrystal.prevLiftSpeed` (`TheoCrystal.cs:31,127-149`): remembers a
    /// nonzero lift for the frame after the moving solid stops lifting.
    pub prev_lift_speed: Vec2,
    /// Set by `Holdable.Release` (via `Player.Throw`/`Drop`): while held the
    /// crystal's Depth is `player.Depth - 1`, so its own Update already ran
    /// before `Player.Update` this frame; the release restores `idleDepth`
    /// but the entity list re-sorts only at the next `BeforeUpdate`, so the
    /// crystal does not run its free motion until the following frame.
    pub just_released: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeartGemSnapshot {
    /// Idle, one-frame pre-freeze yield, frozen yield, or time-rate cutscene.
    pub phase: u8,
    pub wait_frames: u8,
    pub collected: bool,
}

/// Per-entity `HeartGemDoor` runtime (`HeartGemDoor.cs:126-157`, `:176-291`), in
/// map order. The door's two runtime `Solid`s are `TopSolid` (from the level top to
/// the door top) and `BotSolid` (from the door bottom to the level bottom); an
/// opened door has them shifted apart by `open_distance`. `phase` follows
/// `Routine`: 0 = the `Counter` fill loop, 1 = waiting 0.5 s, 2 = opened + waiting
/// 0.6 s, 3 = the open-percent slide, 4 = finished (or opened at load).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeartGemDoorSnapshot {
    pub opened: bool,
    pub counter: f32,
    pub phase: u8,
    pub wait_timer: f32,
    pub p2: f32,
    pub top_y: f32,
    pub bot_y: f32,
    pub top_from: f32,
    pub top_to: f32,
    pub bot_from: f32,
    pub bot_to: f32,
    pub open_distance: f32,
    pub remainder_top: f32,
    pub remainder_bot: f32,
    pub requires: i32,
    /// `SaveData.TotalHeartGems` as far as the door's fill loop is concerned
    /// (`min(HeartGems, Requires)` is the Counter target).
    pub gems: i32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreMode {
    #[default]
    None,
    Hot,
    Cold,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RisingLavaSnapshot {
    /// Entity.Position, which is also the top-left of the 340x120 lethal hitbox.
    pub position: Vec2,
    pub waiting: bool,
    pub ice_mode: bool,
    pub intro: bool,
    pub delay: f32,
    pub initialized: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SandwichLavaSnapshot {
    /// Entity.Position, shared by the bottom hitbox and the visual components.
    pub position: Vec2,
    pub start_x: f32,
    pub waiting: bool,
    pub ice_mode: bool,
    pub leaving: bool,
    pub persistent: bool,
    pub removed: bool,
    pub delay: f32,
    pub leave_timer: f32,
    /// Source-local LavaRect offsets; kept to preserve Waiting/leaving lifecycle.
    pub top_rect_y: f32,
    pub bottom_rect_y: f32,
    pub initialized: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GliderSnapshot {
    /// Actor.Position: bottom-center of the 8x10 body collider.
    pub position: Vec2,
    pub speed: Vec2,
    pub remainder: Vec2,
    pub held: bool,
    pub cannot_hold_timer: f32,
    pub gravity_timer: f32,
    pub no_gravity_timer: f32,
    pub high_friction_timer: f32,
    /// Glider.OnSquish removes the actor when both wiggle searches fail.
    pub removed: bool,
    /// `Glider.bubble` (`Glider.cs:40,59`): a bubbled glider ignores gravity
    /// and instead hovers at `startPos + UnitY * platformSine.Value`
    /// (`Glider.cs:244-247`).
    pub bubble: bool,
    pub start: Vec2,
    /// `platformSine.Counter` for `new SineWave(0.3f)` (`Glider.cs:76`).
    pub platform_sine_counter: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CloudSnapshot {
    /// Vanilla Cloud.Update phase: 0 waiting, 1 rebounding, 2 returning, 3 broken (fragile).
    pub phase: u8,
    /// Vertical speed integrated by the cloud's source-ordered state machine.
    pub speed: f32,
    /// Integer JumpThru position used for collision and carrying.
    pub position: Vec2,
    /// Platform movementCounter retained by MoveV across frames.
    pub remainder_y: f32,
    /// Original entity position captured before the runtime map is moved.
    pub start: Vec2,
    /// `Cloud.fragile` (`Cloud.cs:31`, constructor `:48-50`): a fragile (pink) cloud
    /// disappears at the top of its rebound instead of returning to `startY`.
    pub fragile: bool,
    /// `Cloud.Collidable` (`Cloud.cs:103`, `:141-145`, `:178`): a fragile cloud only
    /// collides while ridden, and vanishes on launch until `respawnTimer` expires.
    pub collidable: bool,
    /// `Cloud.respawnTimer` (`Cloud.cs:94-107`, `:180`): seconds until a broken
    /// fragile cloud reappears at `startY` with `Collidable = true`.
    pub respawn_timer: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeekerSnapshot {
    /// Actor.Position / physics-hitbox center.
    pub position: Vec2,
    /// `Seeker.Speed` (`Seeker.cs:131`).
    pub speed: Vec2,
    /// `Actor.movementCounter`.
    pub remainder: Vec2,
    /// Vanilla Seeker StateMachine state (`Idle=0 .. Returned=7`, `Seeker.cs:64-78`).
    pub state: u8,
    /// `Monocle.Coroutine.waitTimer` of the running state coroutine.
    pub state_timer: f32,
    /// Whether the StateMachine's `currentCoroutine` is Active.
    pub coroutine_active: bool,
    /// Which `yield` the state coroutine is parked at.
    pub coroutine_phase: u8,
    /// `StateMachine.Locked` (true through `StRegenerate`).
    pub locked: bool,
    /// `Entity.Collidable` (false through `StRegenerate`).
    pub collidable: bool,
    /// `Seeker.attackSpeed` (`Seeker.cs:176`).
    pub attack_speed: f32,
    /// `Seeker.attackWindUp` (`:177`).
    pub attack_wind_up: bool,
    /// `Seeker.strongSkid` (`:186`).
    pub strong_skid: bool,
    /// `Seeker.spotted` (`:93`).
    pub spotted: bool,
    /// `Seeker.canSeePlayer` (`:95`).
    pub can_see_player: bool,
    /// `Seeker.lastSpottedAt` (`:87`).
    pub last_spotted_at: Vec2,
    /// `Seeker.lastPathTo` (`:89`).
    pub last_path_to: Vec2,
    /// `Seeker.path` (`:109`), already expanded by `Pathfinder.Find`.
    pub path: Vec<Vec2>,
    /// `Seeker.pathIndex` (`:110`).
    pub path_index: i32,
    /// `Seeker.lastPathFound` (`:107`).
    pub last_path_found: bool,
    /// `Seeker.facing` (`:126`), +1 right / -1 left.
    pub facing: i32,
    /// `Seeker.spriteFacing` (`:127`).
    pub sprite_facing: i32,
    /// `Seeker.patrolWaitTimer` (`:157`).
    pub patrol_wait_timer: f32,
    /// `Seeker.spottedLosePlayerTimer` (`:165`).
    pub spotted_lose_player_timer: f32,
    /// `Seeker.spottedTurnDelay` (`:166`).
    pub spotted_turn_delay: f32,
    /// `idleSineX.Counter` / `.Value` (`SineWave(0.5f)`, `Seeker.cs:294`).
    pub idle_sine_x_counter: f32,
    pub idle_sine_x_value: f32,
    /// `idleSineY.Counter` / `.Value` (`SineWave(0.7f)`, `Seeker.cs:295`).
    pub idle_sine_y_counter: f32,
    pub idle_sine_y_value: f32,
    /// `Seeker.random` (`new Random(LoadSeed)` in `Added`, `Seeker.cs:247`).
    pub random_seed_array: Vec<i32>,
    pub random_inext: i32,
    pub random_inextp: i32,
}

impl Default for SeekerSnapshot {
    fn default() -> Self {
        Self {
            position: Vec2::default(),
            speed: Vec2::default(),
            remainder: Vec2::default(),
            state: 0,
            state_timer: 0.0,
            coroutine_active: false,
            coroutine_phase: 0,
            locked: false,
            collidable: true,
            attack_speed: 0.0,
            attack_wind_up: false,
            strong_skid: false,
            spotted: false,
            can_see_player: false,
            last_spotted_at: Vec2::default(),
            last_path_to: Vec2::default(),
            path: Vec::new(),
            path_index: 0,
            last_path_found: false,
            facing: 1,
            sprite_facing: 1,
            patrol_wait_timer: 0.0,
            spotted_lose_player_timer: 0.0,
            spotted_turn_delay: 0.0,
            idle_sine_x_counter: 0.0,
            idle_sine_x_value: 0.0,
            idle_sine_y_counter: 0.0,
            idle_sine_y_value: 0.0,
            random_seed_array: Vec::new(),
            random_inext: 0,
            random_inextp: 0,
        }
    }
}

/// `PlayerSeeker` (`PlayerSeeker.cs`), the MirrorTemple `void` room's statue
/// that the player steers through the `Input.Aim` joystick.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerSeekerSnapshot {
    /// `Actor.Position`; its `Hitbox(10, 10, -5, -5)` is centred here.
    pub position: Vec2,
    pub speed: Vec2,
    /// `Actor.movementCounter`.
    pub remainder: Vec2,
    /// `Facings`: +1 right, -1 left (`PlayerSeeker.cs:12`, `:56`).
    pub facing: i32,
    /// Set once `sprite.Play("hatch")` has run at the end of `IntroSequence`.
    pub enabled: bool,
    /// `dashTimer` (`:20`).
    pub dash_timer: f32,
    /// `dashDirection` (`:22`).
    pub dash_direction: Vec2,
    /// Which yield of `IntroSequence` the component coroutine is parked at.
    pub intro_phase: u8,
    /// `Monocle.Coroutine.waitTimer` for that coroutine.
    pub intro_timer: f32,
    /// Whether the `IntroSequence` coroutine is still running.
    pub coroutine_active: bool,
    /// The `seeker` sprite's `hatch` animation (`delay 0.05`, 28 frames,
    /// `goto="idle"`, `Sprites.xml`): frame cursor and timer.
    pub hatching: bool,
    pub hatch_frame: i32,
    pub hatch_timer: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
/// Per-entity Puffer state. `Puffer.cs` gates `Explode()` (`:224`) on `state != States.Gone`
/// (`:552`) and on `cantExplodeTimer <= 0f`, a 0.5 s timer set on spawn (`:167`) that only
/// ticks down while the Puffer is not `Gone` (`:362-365`).
pub struct PufferSnapshot {
    /// Vanilla `Puffer.States` index (Idle, Hit, Gone).
    pub state: u8,
    /// Live `Puffer.Position` (the entity centre), used to find this record from
    /// the interaction loop. This is the raw map position (`Level.LoadLevel`
    /// passes `data.Position + offset`), not the collider centre.
    pub center: Vec2,
    pub cant_explode_timer: f32,
    /// `Puffer.anchorPosition`: the Idle sine wave oscillates around this.
    pub anchor: Vec2,
    /// `Puffer.startPosition`: the bobbed position the Puffer returns to after
    /// being `Gone`.
    pub start_position: Vec2,
    /// `Puffer.idleSine` `SineWave.Counter` (frequency 0.5).
    pub idle_sine_counter: f32,
    /// `Puffer.lastSinePosition`: previous live Position used to correct the
    /// anchor before moving.
    pub last_sine_position: Vec2,
    /// `Puffer.goneTimer`.
    pub gone_timer: f32,
    /// `Actor.movementCounter` of the Puffer's `MoveToX`/`MoveToY`.
    pub remainder: Vec2,
    /// `Puffer.lastSpeedPosition`: where the Puffer last was at the top of its
    /// `Hit` state (or its constructor position while `Idle`). `OnPlayer`
    /// compares `player.Bottom` against this, not against the live position.
    pub last_speed_position: Vec2,
    /// `Puffer.cannotHitTimer` (0.1 s after each `OnPlayer` interaction).
    pub cannot_hit_timer: f32,
    /// `Puffer.hitSpeed` in the `Hit` state.
    pub hit_speed: Vec2,
}

/// One live `FireBall` (`FireBall.cs:6-256`). `Added` (`:96-114`) keeps the
/// map's `index == 0` ball and spawns `amount - 1` further balls in the same
/// scene, all sharing the `nodes` polyline but starting at different
/// `percent` phases. Every frame `Update` (`:116-142`) advances `percent`
/// along the polyline and publishes `Position`, which is what the two
/// `PlayerCollider`s test against.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FireBallSnapshot {
    /// Index into `Map.entities` of the map's owner `fireBall` element.
    pub owner: u32,
    /// `nodes` from the constructor (`data.NodesWithPosition(offset)`): the
    /// map position plus the `node` children.
    pub nodes: Vec<Vec2>,
    /// Cumulative `lengths[i] = lengths[i - 1] + |nodes[i] - nodes[i - 1]|`.
    pub lengths: Vec<f32>,
    /// `FireBall.speed = 60f / lengths[last] * mult`.
    pub speed: f32,
    /// `FireBall.percent`.
    pub percent: f32,
    /// `FireBall.speedMult` (`0` for a freshly-added ice ball, approaching
    /// `0.5`; `1` for a hot ball).
    pub speed_mult: f32,
    /// `FireBall.iceMode`.
    pub ice_mode: bool,
    /// `FireBall.broken`: a cold ball that bounced the player is
    /// non-collidable until its orbit wraps around at the end of an open
    /// path (`nodes[last] != nodes[0]`).
    pub broken: bool,
    /// `FireBall.Position` (the circle-6 centre).
    pub position: Vec2,
}

/// One runtime-spawned `Snowball` (`Snowball.cs:34-110`), the cliffside wind-attack hazard.
/// `WindAttackTrigger.OnEnter` (`WindAttackTrigger.cs:13-21`) adds it to the scene; from then
/// on it drifts left at 200 px/s along a sine bob and top-bounces the player through its second
/// `PlayerCollider` before destroying itself (`Snowball.Destroy` only clears `Collidable`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SnowballState {
    /// True once `UpdateLists` has moved the queued entity into the scene. `pending` covers
    /// the one frame between `Scene.Add` (inside `Player.Update`'s trigger pass) and the next
    /// `EntityList.UpdateLists`.
    pub active: bool,
    pub pending: bool,
    /// `Snowball.Collidable`/`Visible`: cleared by `Destroy()` after a bounce.
    pub collidable: bool,
    /// `Entity.Position` (fractional - never rounded by the sine motion).
    pub position: Vec2,
    /// `Snowball.atY`: the centre line `base.Y = atY + 4f * sine.Value`.
    pub at_y: f32,
    /// `Snowball.resetTimer` (0.8 s while off the left of the camera before respawning).
    pub reset_timer: f32,
    /// `Snowball.sine` `SineWave.Counter` (frequency 0.5, reset to 0 on every spawn).
    pub sine_counter: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CassetteManagerSnapshot {
    /// Whether Level.LoadLevel has run CassetteBlockManager.OnLevelStart.
    pub initialized: bool,
    /// The non-level-music manager creates its cassette song on its first
    /// Update and does not call AdvanceMusic until the following frame.
    pub startup_music_pending: bool,
    /// Accumulated sixteenth-note time, advanced in single precision.
    pub beat_timer: f32,
    pub beat_index: u8,
    pub current_index: u8,
    pub max_beat: u8,
    pub tempo_mult: f32,
    /// `Celeste.Session.Cassette` (`Session.cs:90`) for an A-side chapter: the cassette tape has
    /// been taken (`Cassette.CollectRoutine`, `Cassette.cs:176`). This is **chapter state, not room
    /// state**: once it is true the manager is never constructed at all - `Level.ShouldCreateCassetteManager`
    /// is `!Session.Cassette` for `AreaMode.Normal` (`Level.cs:278-288`) and gates both the
    /// construction at `Level.cs:657` and `OnLevelStart` at `Level.cs:1355-1358` - so nothing ever
    /// calls `CassetteBlock.SetActivatedSilently` (`CassetteBlock.cs:392-394`, whose only caller is
    /// `CassetteBlockManager.SilentUpdateBlocks`, `CassetteBlockManager.cs:197-206`) and every
    /// `CassetteBlock` keeps the `Collidable = false` its constructor set
    /// (`CassetteBlock.cs:70-76`).
    ///
    /// It sits beside `initialized` rather than on `Simulator` because
    /// `initialize_cassette_blocks` has to see it on the room-transition path
    /// (`load_transition_room`, `sim.rs:10148`), where only the snapshot and the map are in hand,
    /// and because it must survive that re-initialization.
    pub tape_taken: bool,
}

impl Default for CassetteManagerSnapshot {
    fn default() -> Self {
        Self {
            initialized: false,
            startup_music_pending: false,
            beat_timer: 0.0,
            beat_index: 0,
            current_index: 0,
            max_beat: 0,
            tempo_mult: 1.0,
            tape_taken: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TempleGateSnapshot {
    /// Original top-left entity position restored after SetHeight.
    pub position: Vec2,
    pub current_height: f32,
    pub closed_height: f32,
    pub open: bool,
    pub triggered: bool,
    /// `TempleGate.Types` (`TempleGate.cs:11-19`) as decoded from the map's `type` attribute
    /// (`:72-74`), in the enum's own order: 0 `NearestSwitch`, 1 `CloseBehindPlayer`,
    /// 2 `CloseBehindPlayerAlways`, 3 `HoldingTheo`, 4 `TouchSwitches`,
    /// 5 `CloseBehindPlayerAndTheo`. It picks the `Awake` start state (`:77-112`), which
    /// transition runs, and whether a `DashSwitch` may claim the gate (`DashSwitch.cs:237-238`).
    pub gate_type: u8,
    /// `SwitchOpen`'s / `CheckTouchSwitches`' alarm position (`TempleGate.cs:124-132`,
    /// `:197-212`): 0 idle (or, for `TouchSwitches`, still waiting for `Switch.Check`),
    /// 1 the first 0.2 s before the shake, 2 the second 0.2 s before `Open()`,
    /// 3 the 0.5 s `sprite.Play("open")` beat, 4 the 0.2 s shake beat.
    pub alarm_stage: u8,
    pub alarm_timer: f32,
    /// `TempleGate.ClaimedByASwitch` (`TempleGate.cs:35`): `DashSwitch.GetGate`
    /// (`DashSwitch.cs:231-253`) marks the gate it picked so a second switch skips it.
    pub claimed: bool,
    /// `HoldingTheo`'s `holdingWaitTimer` (`TempleGate.cs:51`, 0.2 s after every `Open`/`Close`,
    /// `:137`/`:156`), counted down before the proximity toggle is allowed to run (`:248-251`).
    pub holding_wait: f32,
    /// `drawHeight` / `drawHeightMoveSpeed` / `lockState` (`TempleGate.cs:45-53`). `drawHeight`
    /// tracks `max(4, Collider.Height)` at 200 px/s while opening and 300 px/s while closing
    /// (`:269`), and `lockState` is exactly `drawHeight != max(4, Collider.Height)` - it gates the
    /// next frame's `HoldingTheo` toggle (`:252`, `:207-210`).
    pub draw_height: f32,
    pub draw_speed: f32,
    pub lock_state: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CassetteBlockSnapshot {
    /// Current Solid position, including the two one-pixel ShiftSize phases.
    pub position: Vec2,
    pub start: Vec2,
    pub width: f32,
    pub height: f32,
    pub index: u8,
    pub activated: bool,
    pub collidable: bool,
    /// `Platform.LiftSpeed` published by the last `ShiftSize` -> `MoveV(amount)`.
    /// The actor grace window keeps it readable for `LiftSpeedGraceTime` (0.16 s)
    /// so a `WallJump`'s side-solid fallback can adopt it (`Player.cs:2570-2576`).
    pub lift_speed: Vec2,
    pub lift_until: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpinnerSnapshot {
    /// CrystalStaticSpinner world-space center.
    pub position: Vec2,
    /// Per-instance Calc.Random.NextFloat offset used by Scene.OnInterval.
    pub offset: f32,
    pub visible: bool,
    pub collidable: bool,
    /// `CrystalStaticSpinner.Destroy` (`CrystalStaticSpinner.cs:416-440`)
    /// calls `RemoveSelf()`, which queues the entity for removal from the
    /// scene/tracker on the next `EntityList.UpdateLists`. A removed spinner
    /// no longer ticks `Update` and no longer registers a `PlayerCollider` or
    /// a `CollideFirst<CrystalStaticSpinner>` hit.
    pub destroyed: bool,
}

/// Per-entity `Celeste.CrushBlock` attack state. `CrushBlock` is a `Solid`
/// whose `OnDashCollide` (`CrushBlock.cs:274-282`) either turns on the crusher's
/// attack and returns `DashCollisionResults.Rebound`, or declines and lets
/// `Player.OnCollideH`/`OnCollideV` run its ordinary stop. The decision comes
/// from `CanActivate` (`CrushBlock.cs:284-303`), which reads `canActivate`,
/// `crushDir`, the `axes` limits and the `giant`/`chillout` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CrushReturnPoint {
    /// `CrushBlock.MoveState.From` (`CrushBlock.cs:34-44`): the Solid's
    /// `Position` when `Attack` pushed the waypoint.
    pub from: Vec2,
    /// `CrushBlock.MoveState.Direction`: the `crushDir` that produced it.
    pub direction: Vec2,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CrushBlockSnapshot {
    /// `CrushBlock.canActivate` (`CrushBlock.cs:49,290,329,426`). Starts true;
    /// `Attack` clears it and `AttackSequence` sets it again 0.4 s later unless
    /// the block is `chillout`.
    pub can_activate: bool,
    /// `CrushBlock.crushDir` (`CrushBlock.cs:51,290,328,562`). `Vector2.Zero`
    /// while idle or returning.
    pub crush_dir: Vec2,
    /// `AttackSequence().yield return 0.4f` wind-up wait timer
    /// (`CrushBlock.cs:423`), counted down with `Monocle.Coroutine`'s
    /// `waitTimer` semantics.
    pub wind_up_timer: f32,
    /// Live Solid `Position` (integer top-left of the collider).
    pub position: Vec2,
    /// `Platform.movementCounter`: sub-pixel remainder of the crusher's travel.
    pub remainder: Vec2,
    /// `AttackSequence`'s local `speed` (px/s): approaches 240 while attacking
    /// and 60 while returning.
    pub speed: f32,
    /// Which `yield` of `AttackSequence` the coroutine is parked on:
    /// 0 idle/finished, 1 fresh `Replace` (first `MoveNext` pending),
    /// 2 wind-up wait, 3 travel loop, 4 post-impact wait, 5 return loop body,
    /// 6 waypoint wait, 7 removed (fell out of the room).
    pub phase: u8,
    /// Generic timer for phases 4 and 6.
    pub phase_timer: f32,
    /// `CrushBlock.returnStack` (`CrushBlock.cs:53,362-365,590-604`).
    pub return_stack: Vec<CrushReturnPoint>,
}

impl Default for CrushBlockSnapshot {
    fn default() -> Self {
        Self {
            // `canActivate = true` in the constructor (`CrushBlock.cs:92`).
            can_activate: true,
            crush_dir: Vec2::default(),
            wind_up_timer: 0.0,
            position: Vec2::default(),
            remainder: Vec2::default(),
            speed: 0.0,
            phase: 0,
            phase_timer: 0.0,
            return_stack: Vec::new(),
        }
    }
}

/// Per-entity `Celeste.DashBlock` break state (`DashBlock.cs:7`). `OnDashed`
/// (`DashBlock.cs:131-139`) breaks the block unless `canDash` is false and the
/// player is neither state 5 nor 10 (`Player.cs:3149-3177`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DashBlockSnapshot {
    /// `DashBlock.Break` already ran: `Collidable = false` and either
    /// `RemoveAndFlagAsGone` or `RemoveSelf` (`DashBlock.cs:114-122`).
    pub broken: bool,
}

/// Per-entity `Celeste.AngryOshiro` state (map entity name `friendlyGhost`,
/// `Level.cs:772-775`). It chases the player from the left edge of the screen
/// and can be bounced on during its Attack state (`StAttack = 2`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OshiroSnapshot {
    /// StateMachine state (`Chase=0, ChargeUp=1, Attack=2, Dummy=3, Waiting=4, Hurt=5`).
    pub state: u8,
    /// `Entity.Position` (circle center is `position + (collider_x, 4)`).
    pub position: Vec2,
    /// `Collider.Position.X` (3 at rest, -48 during respawn).
    pub collider_x: f32,
    pub camera_x_offset: f32,
    pub y_approach_speed: f32,
    pub attack_speed: f32,
    pub attack_index: i32,
    /// StateMachine coroutine wait timer (`Coroutine.waitTimer`).
    pub wait_timer: f32,
    /// Which `yield` the state coroutine is parked at.
    pub coroutine_phase: u8,
    pub coroutine_active: bool,
    pub do_respawn_anim: bool,
    pub visible: bool,
    pub collidable: bool,
}

impl Default for OshiroSnapshot {
    fn default() -> Self {
        Self {
            state: 4,
            position: Vec2::default(),
            collider_x: 3.0,
            camera_x_offset: -48.0,
            y_approach_speed: 100.0,
            attack_speed: 0.0,
            attack_index: 0,
            wait_timer: 0.0,
            coroutine_phase: 0,
            coroutine_active: false,
            do_respawn_anim: false,
            visible: false,
            collidable: true,
        }
    }
}

/// Per-entity `Celeste.LightningBreakerBox : Solid` (map name `lightningBlock`).
/// A 32x32 Solid that bobs on a `SineWave`, sinks while the player rides it,
/// and reacts to a dash through `OnDashCollide`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LightningBoxSnapshot {
    /// `LightningBreakerBox.health` (starts at 2, `:143`).
    pub health: i8,
    /// `Break()` ran: the Solid became non-collidable.
    pub broken: bool,
    /// `LightningBreakerBox.start` (map position, 32x32 top-left).
    pub start: Vec2,
    /// `Actor.movementCounter`.
    pub remainder: Vec2,
    /// `sine` counter (`new SineWave(0.5f)`, starts at 0).
    pub sine_counter: f32,
    /// `LightningBreakerBox.sink` (0..1 while ridden).
    pub sink: f32,
    /// Awake spike probes around the box.
    pub spikes_up: bool,
    pub spikes_down: bool,
    pub spikes_left: bool,
    pub spikes_right: bool,
    /// `bounce` Wiggler (`Wiggler.Create(1f, 0.5f)` with `StartZero=false`):
    /// started on the first `Dashed` hit, moving the Solid by
    /// `bounce.Value * bounceDir * 12f` (`LightningBreakerBox.cs:236`).
    pub bounce_active: bool,
    pub bounce_counter: f32,
    pub bounce_sine: f32,
    pub bounce_dir: Vec2,
}

impl Default for LightningBoxSnapshot {
    fn default() -> Self {
        Self {
            health: 2,
            broken: false,
            start: Vec2::default(),
            remainder: Vec2::default(),
            sine_counter: 0.0,
            sink: 0.0,
            spikes_up: false,
            spikes_down: false,
            spikes_left: false,
            spikes_right: false,
            bounce_active: false,
            bounce_counter: 0.0,
            bounce_sine: 0.0,
            bounce_dir: Vec2::default(),
        }
    }
}

/// Per-entity Bumper state. `position` is its live Entity.Position (the
/// centre of the Circle(12) collider), while `sine_counter` is the randomized
/// SineWave phase which advances at 0.44 radians per second.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BumperSnapshot {
    /// Immutable room position passed to Bumper's constructor.
    pub anchor: Vec2,
    pub position: Vec2,
    pub sine_counter: f32,
    /// Bumper's own respawn timer. This belongs to the entity rather than
    /// Player, because its moving position cannot safely identify it.
    pub respawn_timer: f32,
    /// `Bumper.node`: when present the constructor installs a looping
    /// `Tween` that moves `anchor` between the constructor position and this
    /// node (`Bumper.cs:60-81`).
    pub node: Option<Vec2>,
    /// `Monocle.Tween.TimeLeft` of the anchor tween. Starts at the 1.818 s
    /// duration and is reset to it on every loop completion.
    pub tween_time_left: f32,
    /// `Bumper.goBack`: toggled when the tween completes, choosing the
    /// direction of the next `Vector2.Lerp`.
    pub tween_go_back: bool,
    /// Current `Bumper.anchor` interpolated by the tween.
    pub tween_anchor: Vec2,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LookoutSnapshot {
    pub interacting: bool,
    /// `Lookout.Removed` restores the player state but deliberately does not
    /// clear the entity-owned interaction flag.
    pub removed: bool,
    /// 0 idle, 1 Dummy alignment, 2 pre-HUD wait, 3 HUD ease-in,
    /// 4 camera control, 5 HUD ease-out, 6 long-distance exit wipe.
    pub phase: u8,
    pub timer: f32,
    /// `DummyWalkToExact`'s `last = Math.Sign(base.X - x)` from its entry
    /// frame; the walk's overstep test compares against it on every resume.
    pub walk_last: f32,
    /// `Interact` only schedules `LookRoutine`; its first `MoveNext` (the
    /// `StateMachine.State = 11` assignment) happens on the next update.
    pub just_started: bool,
    pub position: Vec2,
    pub cam_start: Vec2,
    pub cam: Vec2,
    pub cam_speed: Vec2,
    /// Camera position captured before the long-distance FadeWipe begins.
    pub wipe_start: Vec2,
    pub node: u16,
    pub node_percent: f32,
    pub hud_easer: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RefillSnapshot {
    /// Regular diamond (one dash) or pink Farewell diamond (two dashes).
    pub two_dashes: bool,
    /// `oneUse` removes the entity instead of respawning after 2.5 seconds.
    pub one_use: bool,
    /// Remaining seconds before `Respawn` restores collidability. Touching a
    /// refill while `UseRefill` succeeds sets this to 2.5.
    pub respawn_timer: f32,
    /// Mirrors the entity `Collidable` flag. The 16x16 PlayerCollider only
    /// fires while this is true.
    pub collidable: bool,
    /// One-use refills remove themselves from the room after the shatter
    /// coroutine; the snapshot stays indexed for split-simulation stability.
    pub removed: bool,
}

/// Vanilla `FallingBlock` Solid coroutine state. `position` is the block's
/// top-left corner, matching both `Entity.Position` and the Solid collider.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FallingBlockSnapshot {
    /// 0 waiting for a trigger, 1 shaking, 2 player-wait before the drop,
    /// 3 falling, 4 impact landing shake, 5 landed permanently (Safe),
    /// 6 resting on a platform below while waiting to fall again.
    pub phase: u8,
    pub position: Vec2,
    /// Original room position captured before the runtime map is moved.
    pub start: Vec2,
    /// Platform movementCounter retained by MoveVCollideSolids across frames.
    pub remainder_y: f32,
    /// Current vertical fall speed, approached toward 160 px/s at 500 px/s^2.
    pub fall_speed: f32,
    /// Remaining seconds of the pre-drop shake or the impact landing shake.
    pub shake_timer: f32,
    /// Remaining seconds of the player-wait window before the drop, or the
    /// 0.1-second platform-rest tick.
    pub wait_timer: f32,
    /// Public `FallDelay` seconds the sequence waits after triggering.
    pub fall_delay: f32,
    /// `Triggered` set by OnStaticMoverTrigger; also forces PlayerWaitCheck.
    pub triggered: bool,
    pub collidable: bool,
    pub removed: bool,
    pub safe: bool,
}

/// Vanilla `ExitBlock` state. The Solid starts collidable unless `Awake`
/// finds the player inside it, then closes permanently after the player has
/// cleared its original rectangle.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExitBlockSnapshot {
    pub position: Vec2,
    pub collidable: bool,
}

/// Vanilla `InvisibleBarrier` state. The constructor starts non-collidable;
/// its first Update either enables the Solid permanently or, when the player
/// overlaps it, leaves it non-collidable and deactivates the entity forever.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InvisibleBarrierSnapshot {
    pub position: Vec2,
    pub initialized: bool,
    pub collidable: bool,
}

/// Vanilla `Killbox` hysteresis state. The entity collider is parked while
/// non-collidable, so its source position is retained for later reactivation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KillboxSnapshot {
    pub position: Vec2,
    pub collidable: bool,
}

fn default_stamina() -> f32 {
    110.0
}
fn default_dashes() -> u8 {
    1
}
fn default_facing() -> bool {
    true
}
fn default_frame_delta_time() -> f32 {
    0.016_666_7
}

/// The handful of `PlayerSprite` animations that carry `carry="..."` frame
/// metadata in `Content/Graphics/Sprites.xml` (all other player animations
/// have `CarryYOffset == 0`), plus the two animations whose `CurrentAnimationID`
/// gates `Player.UpdateSprite`'s body (`"throw"`, `"dreamDashOut"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarryAnim {
    #[default]
    Other,
    IdleCarry,
    RunCarry,
    JumpCarry,
    FallCarry,
    Throw,
    DreamDashOut,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[repr(C)]
pub struct PlayerSnapshot {
    pub pos: Vec2,
    pub speed: Vec2,
    pub state: PlayerState,
    /// `Monocle.StateMachine.PreviousState` (`Monocle/StateMachine.cs`): the state the
    /// machine held when the current one began. The trace does not export it, so the gate
    /// restores it from the row *before* the segment's anchor - which is also the state the
    /// game read when it entered the intro state, since the rows between are the stalled
    /// transition frames. `Player.IntroJumpCoroutine` is its one physics-relevant reader:
    /// `bool wasSummitJump = StateMachine.PreviousState == 10;` (`Player.cs:5998`, and again
    /// at `:6048`).
    pub previous_state: PlayerState,
    pub facing: bool,
    pub dashes: u8,
    /// `Player.MaxDashes`, which is `PlayerInventory.Dashes` for the live
    /// session (`Player.cs` MaxDashes, `PlayerInventory.cs:8-20`). `RefillDash`
    /// restores to this value, never to a hardcoded one (`Player.cs` RefillDash):
    /// the Prologue carries zero dashes, The Summit/Core/Epilogue carry two.
    pub max_dashes: u8,
    /// `PlayerInventory.NoRefills` (`PlayerInventory.cs:28`), which suppresses
    /// the ground/swim `RefillDash` at `Player.cs:1602`.
    pub no_refills: bool,
    pub stamina: f32,
    /// Geometric `Player.OnGround()` value exposed by the portable snapshot
    /// after every entity in the Scene has updated.
    pub on_ground: bool,
    /// Source-private `Player.onGround` captured during Player.Update, before
    /// later room entities such as ZipMover can carry or push the player.
    pub player_on_ground: bool,
    /// Distinguishes legacy/input snapshots from a persisted internal ground
    /// value so segmented simulation can resume the one-frame separation.
    pub player_on_ground_initialized: bool,
    pub ducking: bool,
    /// `Player.wasDucking` (`Player.cs:461`), the source's own copy of the
    /// previous `Player.Ducking`. `Player.Update` syncs it on every frame it
    /// runs (`Player.cs:1921-1924`), and the only exit that skips that sync is
    /// the death early-return at `Player.cs:1907`, so on every non-death
    /// post-`Player.Update` capture it equals the computed `Ducking` property
    /// (`Player.cs:1005-1028`). The harness keeps it as the ducking witness of
    /// last resort: a trace without the computed `ducking` key still carries
    /// this one.
    pub was_ducking: bool,
    /// `Player.holdCannotDuck` (`Player.cs:465`). `NormalUpdate`'s duck block
    /// refuses to re-enter the duck hitbox while it is set and a holdable is in
    /// hand (`Player.cs:3652`), and only clears it once the player is grounded
    /// and no longer holding down (`Player.cs:3669-3671`). It is written while
    /// falling with a slow-fall holdable (`Player.cs:3745-3748`) and when the
    /// pickup tween completes on the ground with down held
    /// (`Player.cs:5128-5131`).
    pub hold_cannot_duck: bool,
    pub can_dream_dash: bool,
    pub dead: bool,
    pub death_freeze_pending: bool,
    pub respawn_frames: u16,
    pub current_room_bounds: Option<Rect>,
    pub transition_room_bounds: Option<Rect>,
    pub transition_direction: Vec2,
    pub transition_target: Vec2,
    pub transition_timer: f32,
    /// Set by transition completion so its next NormalUpdate can preserve the
    /// source transition's immediate player-state ordering.
    pub post_transition_normal_updates: u8,
    /// Level.Camera.Position used by camera-driven hazards.
    pub camera: Vec2,
    pub camera_initialized: bool,
    /// `Player.CameraAnchor` / `CameraAnchorLerp` / `CameraAnchorIgnoreX/Y`
    /// (`Player.cs:413-419`), written by `CameraAdvanceTargetTrigger`. Exported in
    /// the trace's `p` object, so `camera_target` can reproduce the game's target.
    pub camera_anchor: Vec2,
    pub camera_anchor_lerp: Vec2,
    pub camera_anchor_ignore_x: bool,
    pub camera_anchor_ignore_y: bool,
    /// Per-`Map::camera_triggers` `Trigger.PlayerIsInside` flag (false = "not triggered"
    /// for the camera triggers). `Player.Update`'s trigger pass flips it and runs the
    /// trigger's `OnStay`/`OnLeave`, which is what writes the `camera_anchor*` fields above.
    pub camera_triggers_inside: Vec<bool>,
    /// `Level.CameraOffset` (`Level.cs:111`, written by `CameraOffsetTrigger.OnEnter`,
    /// `CameraOffsetTrigger.cs:17-20`, and reset by `Level.LoadLevel`, `Level.cs:438`).
    /// Not exported by the trace, so it starts at the room's decoded default and follows
    /// the trigger entries replayed from the anchor.
    pub camera_offset: Vec2,
    /// Per-`Map::camera_offset_triggers` `Trigger.Triggered` flag. An entering trigger sets
    /// `camera_offset` once; leaving only clears the flag (`CameraOffsetTrigger` has no
    /// `OnLeave`), so the offset persists until another trigger is entered or the room loads.
    pub camera_offset_triggers_inside: Vec<bool>,
    /// `Player.ForceCameraUpdate` (`Player.cs:421`), set by cutscene scripts to keep the camera
    /// following while `InControl` is false (`CameraTargetTrigger.cs` / `Player.cs:1884`).
    pub force_camera_update: bool,
    /// Session.CoreMode observed by CoreModeListener entities.
    pub core_mode: CoreMode,
    /// `Level.InSpace` (`Level.cs:449`, set from `LevelData.Space` at load): the Core's
    /// zero-gravity rooms. `Player.cs:2889-2890`, `2904-2908`, `2954-2955` and the
    /// `DummyUpdate` gravity at `Player.cs:4736-4790` scale their target speed, fall caps and
    /// gravity by `SpacePhysicsMult = 0.6f` (`Player.cs:673`).
    pub in_space: bool,
    /// Player.JustRespawned gates RisingLava and SandwichLava waiting behavior.
    pub just_respawned: bool,
    pub dash_dir: Vec2,
    pub last_aim: Vec2,
    pub before_dash_speed: Vec2,
    pub demo_dashed: bool,
    pub dash_started_on_ground: bool,
    pub dash_end_pending: bool,
    /// `Player.calledDashEvents` (`Player.cs:569`): set by `DashEnd`/`RedDashEnd`
    /// and the coroutine's `CallDashEvents` (`:4221-4274`), cleared by
    /// `DashBegin`/`RedDashBegin`. The trace exports it as `calledDashEvents`.
    pub dash_events_called: bool,
    /// `Player.DashCoroutine`'s local `swapCancel` (`Player.cs:4530-4546`): zeroed per axis
    /// when a swapping `SwapBlock` moving in the dash direction overlaps the player's collider
    /// (one pixel below the dash position). The saved axes multiply the end-of-dash
    /// `DashDir * 160f` launch (`Player.cs:4556-4563`).
    pub dash_swap_cancel: Vec2,
    pub dash_attack_timer: f32,
    pub dash_cooldown_timer: f32,
    pub dash_refill_cooldown_timer: f32,
    /// Global Monocle freeze remaining. While positive, Engine frames advance
    /// but the scene and player state machine do not update.
    pub freeze_timer: f32,
    /// `Celeste.Freeze` requested from an entity's deferred `Removed(scene)`
    /// callback (`EntityList.Remove` only queues the entity; `UpdateLists` runs
    /// the callback in the next unfrozen frame's `Scene.BeforeUpdate`, after
    /// that frame's Engine freeze gate). Applied at the start of that scene
    /// update, so it freezes the frame after.
    pub pending_removed_freeze_timer: f32,
    /// Engine.TimeRate written by HeartGem. Raw engine-frame time remains DT.
    pub time_rate: f32,
    /// Engine.DeltaTime captured once at the beginning of the current raw
    /// engine frame. It is derived from `time_rate`, is not part of the
    /// portable wire snapshot, and prevents an entity that writes TimeRate
    /// mid-frame from changing later entities' delta until the next frame.
    #[serde(skip, default = "default_frame_delta_time")]
    #[doc(hidden)]
    pub frame_delta_time: f32,
    pub state_timer: f32,
    pub boost_target: Vec2,
    pub boost_red: bool,
    pub last_booster_target: Vec2,
    pub booster_reuse_timer: f32,
    /// Mirrors the active Booster's `BoostingPlayer` flag after
    /// `Player.CallDashEvents` consumes `CurrentBooster`.
    pub booster_boosting: bool,
    /// The first `Player.CallDashEvents` after a boost dash begins is consumed
    /// by `CurrentBooster.PlayerBoosted`; `CurrentBooster` is null after it.
    /// A later dash event (a new dash while still in StDash/StRedDash) fires
    /// the room's `DashListener`s, which is what flips `BoostingPlayer` off
    /// (`Booster.OnPlayerDashed`).
    #[serde(default)]
    pub booster_dash_event_consumed: bool,
    /// Per-Booster `max(respawnTimer, cannotUseTimer)` in map order. The
    /// source keeps both timers on each Booster object: `OnPlayer` requires
    /// `respawnTimer <= 0 && cannotUseTimer <= 0 && !BoostingPlayer`
    /// (`Booster.cs:113-120`). A single global timer keyed on the last target
    /// let a second booster's contact clear the first one's respawn wait.
    #[serde(default)]
    pub booster_timers: Vec<f32>,
    /// Ordinal of the booster whose `CurrentBooster`/`BoostingPlayer` the
    /// player currently holds, if any.
    #[serde(default)]
    pub active_booster_index: Option<usize>,
    /// Current `Level.Wind`, advanced by the source WindController rules.
    pub wind: Vec2,
    /// Persistent WindController target selected by the last entered wind trigger.
    pub wind_target: Vec2,
    pub no_wind_timer: f32,
    /// `Player.windMovedUp`: set by `WindMove` on an upward push and cleared at
    /// the end of `Player.Update` (`Player.cs:3130`, `1945`). It selects the
    /// glider's `-32`/`0` `maxFall` targets (`Player.cs:3725`).
    #[serde(default)]
    pub wind_moved_up: bool,
    pub wall_slide_timer: f32,
    pub wall_slide_dir: i8,
    pub jump_grace_timer: f32,
    pub jump_buffer_timer: f32,
    /// Remaining 0.08 second VirtualButton buffer for a normal dash press.
    pub dash_buffer_timer: f32,
    /// Remaining 0.08 second VirtualButton buffer for a crouch-dash press.
    pub crouch_dash_buffer_timer: f32,
    pub auto_jump: bool,
    pub auto_jump_timer: f32,
    pub var_jump_timer: f32,
    pub var_jump_speed: f32,
    pub max_fall: f32,
    /// Player.cs cached moveX. Wallboost reads the previous frame's value
    /// before Update refreshes it from input or forceMoveX.
    pub move_x: i8,
    /// `Input.MoveX.Value` (`Celeste/Input.cs`) as fed for the current frame.
    /// `Solid.MoveHExact` (`Solid.cs:163`) reads the raw move input, not the
    /// force-move override cached in `Player.moveX`.
    #[serde(default)]
    pub raw_input_move_x: i8,
    /// `Player.climbTriggerDir` (`Player.cs:463`): set by `ClimbTrigger`
    /// (`:3552`) and cleared at the start of every `Player.Update` (`:1437`).
    /// `Player.IsRiding(Solid)` (`:3026-3029`) probes the collider shifted one
    /// pixel sideways while it is non-zero, so a wall-grabbing player counts as
    /// a rider of the wall's Solid for that frame.
    #[serde(default)]
    pub climb_trigger_dir: i8,
    pub force_move_x: i8,
    pub force_move_x_timer: f32,
    /// A neutral wall jump performed on the first NormalUpdate after a room
    /// transition retains its launch speed through the following update.
    #[serde(default)]
    pub neutral_wall_jump_friction_delay: u8,
    pub wall_speed_retention_timer: f32,
    pub wall_speed_retained: f32,
    pub wall_boost_timer: f32,
    pub wall_boost_dir: i8,
    /// Deferred horizontal launch used by Player.ClimbHop while the player's
    /// body is still overlapping the ledge wall.
    pub hop_wait_x: i8,
    pub hop_wait_x_speed: f32,
    /// `Actor.LiftSpeed` written by a moving platform before Player.Update.
    /// Actor.Update clears this after the state callback every frame.
    pub current_lift_speed: Vec2,
    /// Last non-zero lift speed retained for `LiftSpeedGraceTime` (0.16 s).
    pub last_lift_speed: Vec2,
    pub lift_speed_timer: f32,
    /// Shared deterministic clock for simulator-native constant-velocity
    /// moving solids. Keeping it in the snapshot makes split simulations
    /// resume from the same platform positions.
    pub moving_solid_time: f32,
    /// Monocle Scene.TimeActive. This intentionally remains f32 so the
    /// long-running spinner interval freeze is represented faithfully.
    pub scene_time_active: f32,
    pub cassette_manager: CassetteManagerSnapshot,
    /// Per-entity CassetteBlock state, in map entity order.
    pub cassette_blocks: Vec<CassetteBlockSnapshot>,
    /// Per-entity vanilla Cassette collected state, in map entity order.
    pub cassettes: Vec<bool>,
    /// Per-entity CrystalStaticSpinner state, in map entity order.
    pub spinners: Vec<SpinnerSnapshot>,
    /// Per-entity Bumper position and randomized SineWave phase, in map
    /// entity order. This is captured from Everest because `Randomize()` is
    /// deliberately not reproducible from a portable map alone.
    pub bumpers: Vec<BumperSnapshot>,
    /// Per-entity Lookout coroutine state, in map entity order.
    pub lookouts: Vec<LookoutSnapshot>,
    /// Per-entity vanilla ZipMover coroutine and Platform movement state, in
    /// map entity order. This keeps segmented simulation composable.
    pub zip_movers: Vec<ZipMoverSnapshot>,
    /// Per-entity hot BounceBlock state, in map entity order.
    pub bounce_blocks: Vec<BounceBlockSnapshot>,
    /// Per-entity vanilla MoveBlock controller and reform state.
    pub move_blocks: Vec<MoveBlockSnapshot>,
    /// Per-entity vanilla TheoCrystal actor and Holdable state.
    pub theo_crystals: Vec<TheoCrystalSnapshot>,
    /// Per-entity vanilla HeartGem collection coroutine state.
    pub heart_gems: Vec<HeartGemSnapshot>,
    /// Per-entity SummitGem state: 0 idle, 1 smash coroutine running
    /// (freeze/TimeRate ramp), 2 removed.
    pub summit_gems: Vec<u8>,
    /// Per-entity Core RisingLava camera-following hazard state.
    pub rising_lavas: Vec<RisingLavaSnapshot>,
    /// Per-entity persistent Core SandwichLava hazard state.
    pub sandwich_lavas: Vec<SandwichLavaSnapshot>,
    /// Per-entity vanilla Glider actor and Holdable state.
    pub gliders: Vec<GliderSnapshot>,
    /// Per-entity vanilla non-fragile Cloud movement state.
    pub clouds: Vec<CloudSnapshot>,
    /// Per-entity Seeker Actor and StateMachine state, in map entity order.
    pub seekers: Vec<SeekerSnapshot>,
    /// `PlayerSeeker` (`PlayerSeeker.cs`): the MirrorTemple `void` room's
    /// player-controlled seeker.
    pub player_seeker: Option<PlayerSeekerSnapshot>,
    /// Per-entity Puffer state, in map entity order.
    pub puffers: Vec<PufferSnapshot>,
    /// Per-ball `FireBall` state: every map `fireBall` owner expands to
    /// `amount` entries (its own `index == 0` ball plus the clones its
    /// `Added` spawns).
    pub fireballs: Vec<FireBallSnapshot>,
    /// Dynamic `Snowball` actors spawned by the room's `windAttackTrigger`s. Unlike map
    /// entities they are constructed at runtime (`WindAttackTrigger.OnEnter`), one per room
    /// load at most (`Scene.Entities.FindFirst<Snowball>() == null`). Empty for every room
    /// whose `windAttackTrigger` has not been entered yet.
    pub snowballs: Vec<SnowballState>,
    /// Whether a `windAttackTrigger` has already been entered in this room load. Each trigger
    /// removes itself after its first `OnEnter`, and only the first one ever spawns a snowball.
    pub snowball_triggered: bool,
    /// Per-entity CloseBehindPlayerAlways TempleGate state.
    pub temple_gates: Vec<TempleGateSnapshot>,
    /// `CoreModeToggle.cooldownTimer` (`CoreModeToggle.cs:12`, `:105`, `:124`, `:128-135`), one
    /// entry per decoded `coreModeToggle` in map order. A toggle refuses to flip again for one
    /// second after it fires, and its own `Update` runs after `Player.Update` in the same frame.
    pub core_mode_toggle_cooldowns: Vec<f32>,
    /// Per-entity vanilla Refill state, in map entity order.
    pub refills: Vec<RefillSnapshot>,
    /// Per-entity vanilla FallingBlock Solid coroutine state, in map entity order.
    pub falling_blocks: Vec<FallingBlockSnapshot>,
    /// Per-entity vanilla ExitBlock collidability, in map entity order.
    pub exit_blocks: Vec<ExitBlockSnapshot>,
    /// Per-entity vanilla InvisibleBarrier first-update state.
    pub invisible_barriers: Vec<InvisibleBarrierSnapshot>,
    /// Per-entity vanilla Killbox collidability, in map entity order.
    pub killboxes: Vec<KillboxSnapshot>,
    /// Per-entity vanilla CrushBlock attack state, in map entity order.
    pub crush_blocks: Vec<CrushBlockSnapshot>,
    /// Per-entity vanilla DashBlock break state, in map entity order.
    pub dash_blocks: Vec<DashBlockSnapshot>,
    /// Per-entity `lightningBlock` (`LightningBreakerBox`) state, in map order.
    #[serde(default)]
    pub lightning_boxes: Vec<LightningBoxSnapshot>,
    /// Per-entity `AngryOshiro` (`friendlyGhost`) state, in map order.
    #[serde(default)]
    pub oshiros: Vec<OshiroSnapshot>,
    /// `OshiroTrigger` entry flags, indexed like `Map::oshiro_triggers`.
    #[serde(default)]
    pub oshiro_triggers_fired: Vec<bool>,
    /// `AngryOshiro` slots (index into `oshiros`) whose `oshiroTrigger`
    /// `OnEnter` ran in `Player.Update` and whose `Scene.Add` therefore only
    /// becomes live on the next frame's `EntityList.UpdateLists`.
    #[serde(default)]
    pub oshiro_spawn_queue: Vec<u8>,
    /// Live `Player.Depth` from the trace. `CassetteFlyCoroutine` leaves it at
    /// -2000000 for its tail, which puts the Refill (depth -100) ahead of the
    /// Player in the entity update order (`RefillRoutine` freezes next frame).
    #[serde(default)]
    pub player_depth: i32,
    /// `RefillRoutine`'s `Celeste.Freeze(0.05f)` when the Refill updates
    /// before the Player; applied on the next live frame before `Player.Update`.
    #[serde(default)]
    pub pending_refill_freeze: bool,
    /// Map-order TheoCrystal index currently held by Player.
    pub holding_theo: Option<u16>,
    /// Map-order Glider index currently held by Player.
    pub holding_glider: Option<u16>,
    pub min_hold_timer: f32,
    /// PickupCoroutine state needed to resume the 0.16 second lift tween.
    pub pickup_old_speed: Vec2,
    pub pickup_old_var_jump_timer: f32,
    pub pickup_timer: f32,
    pub climb_no_move_timer: f32,
    /// `Player.wallBoosting` (`Player.cs:3100`), set by the `WallBooster` conveyor
    /// branch of `ClimbUpdate` and read by the "climbed over the ledge" branch
    /// (`Player.cs:3142-3146`), where a booster releases into `Speed += LiftBoost`
    /// instead of a `ClimbHop`. Private in the source, so the trace cannot carry
    /// it and each segment derives it.
    pub wall_boosting: bool,
    /// The signed vertical target selected by the most recent ClimbUpdate.
    /// Player.Update uses this to limit JumpThru Assist to upward climbing.
    pub last_climb_move: i8,
    pub dream_dash_can_end_timer: f32,
    pub launch_approach_x: Option<f32>,
    pub summit_launch_target_x: f32,
    pub summit_launch_particle_timer: f32,
    pub star_fly_timer: f32,
    pub star_fly_transforming: bool,
    /// Remaining source update frames during which `StarFlyCoroutine` is still
    /// blocked on `while (Sprite.CurrentAnimationID == "startStarFly")`.
    pub star_fly_transform_frames: u8,
    /// `Monocle.Coroutine.waitTimer` of the trailing `yield return 0.1f` after
    /// the `startStarFly` animation and the `while (Speed != Vector2.Zero)`
    /// loop. `0` = still waiting for the speed to reach zero, `> 0` = counting
    /// down, `< 0` = expired and the next update releases the launch.
    pub star_fly_coroutine_wait: f32,
    pub star_fly_speed_lerp: f32,
    pub star_fly_last_dir: Vec2,
    /// `Player.StCassetteFly` (`Player.cs:5590-5638`): the tape's
    /// `Cassette.CollectRoutine` hands the player back through
    /// `StartCassetteFly(nodes[1], nodes[0])`. The curve is
    /// `new SimpleCurve(Position, targetPosition, control)` evaluated through
    /// `Ease.SineInOut`; the trace exports `cassetteFlyLerp` but not the
    /// `SimpleCurve`, so Begin/End/Control are rebuilt from the room's
    /// `cassette` entity `nodes[0]` (control) and `nodes[1]` (target),
    /// `Cassette.cs:231`.
    pub cassette_fly_lerp: f32,
    /// `Monocle.Coroutine.waitTimer` of `CassetteFlyCoroutine`
    /// (`Player.cs:5617-5638`): 0.4 s before the tween loop and 0.2 s after
    /// the loop reaches `cassetteFlyCurve.End`.
    pub cassette_fly_wait: f32,
    /// `CassetteFlyCoroutine` phase: 0 = `Replace`d, first `MoveNext` pending
    /// (the prologue sets Depth and yields 0.4); 1 = 0.4 s wait then the tween
    /// loop; 2 = trailing 0.2 s wait; 3 = finished (`StateMachine.State = 0`).
    pub cassette_fly_stage: u8,
    pub cassette_fly_begin: Vec2,
    pub cassette_fly_end: Vec2,
    pub cassette_fly_control: Vec2,
    pub last_feather_target: Vec2,
    pub feather_reuse_timer: f32,
    pub last_bumper_target: Vec2,
    pub bumper_reuse_timer: f32,
    /// Entity update order between `Player` and the room's `Bumper`s.
    ///
    /// On a room transition the persistent player is added to the scene
    /// before `Level.LoadLevel` adds the room entities
    /// (`Level.cs:1689-1690`), so `Player.Update` - whose tail runs the
    /// `PlayerCollider` pass - executes before `Bumper.Update` publishes the
    /// new `SineWave`/tween position. A collision that frame therefore uses
    /// the position from the end of the previous frame. When the room is
    /// loaded with a freshly constructed player (intro/respawn, `Level.cs:1315-1318`)
    /// the player is added last and the same-frame bumper position is used.
    /// `false` reproduces the fresh-player order (also the historical
    /// simulator order); `true` is the room-transition order.
    pub player_before_bumpers: bool,
    /// Whether `WindController.Update` (the wind ramp plus the `WindMover`
    /// `WindMove` callbacks) runs after `Player.Update` in this room's entity
    /// order. Equal-depth entities are ordered by the scene's entity-list sort,
    /// which is not the same for every room visit: on a transition the
    /// persistent Player is already in the list when `LoadLevel` adds the new
    /// `WindController`, while a freshly built room adds the `WindController`
    /// before constructing the Player - but the resulting equal-depth order is
    /// whatever the list sort produced, not a function of the entry kind alone.
    /// The trace settles it: `WindMove` sets `windTimeout = 0.2f` and
    /// `Player.Update` (which decrements it) runs either side of that write, so
    /// a wind-applied row whose `windTimeout` is exactly `0.2f` (not `0.2f - dt`)
    /// can only come from a wind update that ran after `Player.Update`.
    /// `tas_fidelity` seeds this from that evidence.
    pub wind_after_player: bool,
    /// Whether the room's `HeartGem` entities update before `Player.Update` in the
    /// equal-depth entity list. `HeartGem` (`Depth = 0`, like the Player) adds the
    /// collection `Coroutine` from `PlayerCollider.OnPlayer`; the unstable
    /// `List<T>.Sort(CompareDepth)` tie order decides whether the routine's first
    /// `MoveNext` (the plain `yield return null`) runs later in that same frame or
    /// on the next live frame, shifting `Celeste.Freeze(0.2f)` by one frame.
    /// `tas_fidelity` seeds this from the room table that the trace pins.
    pub heart_gems_before_player: bool,
    /// Whether the room's `SummitGem` entities update before `Player.Update` in the
    /// equal-depth entity list. `SummitGem` (`Depth = 0`) adds `SmashRoutine` from its
    /// `PlayerCollider.OnPlayer`; if the gem's slot precedes the Player's, the
    /// coroutine's first `MoveNext` (full stamina, `Celeste.Freeze(0.1f)`,
    /// `Engine.TimeRate = 0.5f` + one raw-time increment) runs on the next frame
    /// instead of later in the collision frame.
    /// `tas_fidelity` seeds this from the room table that the trace pins.
    pub summit_gems_before_player: bool,
    /// Per-`HeartGemDoor` runtime animation state in map order.
    #[serde(default)]
    pub heart_gem_doors: Vec<HeartGemDoorSnapshot>,
    /// `requires` values of doors whose chapter has enough heart gems
    /// (`SaveData.TotalHeartGems >= Requires`); set by the harness from the trace.
    #[serde(default)]
    pub heart_gem_door_targets: Vec<i32>,
    /// Bitset of ordinary strawberries already attached to the player's
    /// follower train. The bit index is the map entity index.
    pub strawberry_picked_mask: u64,
    pub carried_strawberries: u8,
    /// Follower.DelayTimer for the first ordinary strawberry in the train.
    pub strawberry_follow_delay_timer: f32,
    /// Strawberry.collectTimer for the first ordinary strawberry in the train.
    pub strawberry_collect_timer: f32,
    pub strawberry_collect_index: u16,
    pub strawberry_collect_reset_timer: f32,
    /// `Player.Bounce` can restore the cached StarFly hurtbox as Collider after
    /// `StarFlyEnd` has already restored the normal hurtbox.
    pub star_fly_hitbox_preserved: bool,
    pub last_bounce_target: Vec2,
    pub bounce_reuse_timer: f32,
    /// Legacy portable snapshots may carry a deferred top-bounce. New
    /// FireBall callbacks resolve in the source's same Player.Update frame.
    pub pending_bounce_from_y: Option<f32>,
    /// `FloatySpaceBlock.OnDash` (`FloatySpaceBlock.cs:210-218`) is invoked from inside
    /// `Player.Update`, i.e. before the entity's own `Update` in the same frame (`Depth = -9000`,
    /// `:47`), so the hit has to travel from `on_dash_collide` to `advance_floaty_blocks` through
    /// the snapshot: the entity index `Solid.OnDashCollide` reported plus `Player.OnCollideH`/
    /// `OnCollideV`'s `data.Direction`, a unit axis vector. The `MasterOfGroup && dashEase <= 0.2f`
    /// half of the callback (`:212`) is evaluated by the entity update, which owns the group state.
    pub pending_floaty_dash: Option<(usize, Vec2)>,
    pub explode_launch_boost_timer: f32,
    pub explode_launch_boost_speed: f32,
    /// `Player.gliderBoostTimer` / `gliderBoostDir` (`Player.cs:533,597`): armed by
    /// jumps/dashes, ticked down at the top of `Player.Update` (`:1457-1459`), and read by
    /// `PickupCoroutine` (`:5118-5122`) to launch a freshly picked-up Glider upward.
    pub glider_boost_timer: f32,
    pub glider_boost_dir: Vec2,
    pub badeline_boost_active: bool,
    pub badeline_boost_final: bool,
    pub badeline_boost_phase: u8,
    pub badeline_boost_frame: u8,
    pub badeline_boost_start: Vec2,
    pub badeline_boost_target: Vec2,
    pub last_badeline_boost_target: Vec2,
    pub badeline_boost_entity_origin: Vec2,
    pub badeline_boost_current_position: Vec2,
    pub badeline_boost_relocation_from: Vec2,
    pub badeline_boost_relocation_to: Vec2,
    pub badeline_boost_relocation_elapsed: f32,
    pub badeline_boost_relocation_duration: f32,
    pub badeline_boost_stage: u16,
    pub badeline_boost_relocating: bool,
    pub badeline_boost_collidable: bool,
    pub dummy_moving: bool,
    /// `PlayerSprite.CarryYOffset` (`PlayerSprite.cs:133-139`): vertical offset
    /// of the carried Holdable, read from the current player animation's
    /// metadata (`idle_carry`/`run_carry`/`jump_carry` `carry="..."` in
    /// `Sprites.xml`, values -3..0). `Player.UpdateCarry` (`Player.cs:2951`)
    /// adds it to `Position + carryOffset`. The trace does not export the
    /// sprite animation frame, so replays that anchor while already holding a
    /// Holdable pass the value as a hidden anchor variable.
    pub hold_carry_y_offset: f32,
    /// `Player.carryOffset` (`Player.cs:515`, `UpdateCarry` `:2941-2954`):
    /// offset from `Position` at which a held Holdable is carried. Animated
    /// from `begin = Holding.Entity.Position - Position` to `(0, -12)` by
    /// the `PickupCoroutine` `SimpleCurve`/`CubeInOut` tween (`:5101-5109`).
    pub carry_offset: Vec2,
    /// The `begin` point of the active `PickupCoroutine` tween.
    pub carry_tween_begin: Vec2,
    /// Which player sprite animation is current, as far as it affects
    /// `PlayerSprite.CarryYOffset`. Only the `_carry` animations carry the
    /// `carry="..."` metadata in `Sprites.xml`.
    pub carry_anim: CarryAnim,
    /// Current frame index inside the animation's `carry` table.
    pub carry_anim_frame: u8,
    /// `Monocle.Sprite.animationTimer`.
    pub carry_anim_timer: f32,
    /// `Monocle.Sprite.Animating`.
    pub carry_anim_playing: bool,
    /// Whether a replayed segment was anchored while already holding, so the
    /// hidden constant `hold_carry_y_offset` stands in for the unknown
    /// animation frame until the animation is observed to change.
    pub carry_anim_anchored: bool,
    /// First `Sprite.Play` after the anchor: adopt the animation it selects
    /// without restarting it (the game was already mid-animation).
    pub carry_anim_anchor_pending: bool,
    /// `Player.Sprite.Scale.Y` (`PlayerSprite.CarryYOffset` multiplies by it).
    pub sprite_scale_y: f32,
    /// `Monocle.Sprite.Rate` (0.5 in space, 1 otherwise, `Player.cs:2239-2249`).
    pub sprite_rate: f32,
    pub dummy_gravity: bool,
    pub dummy_friction: bool,
    pub dummy_maxspeed: bool,
    /// `AscendManager.Routine` (`AscendManager.cs:249-363`) phase of the room's
    /// `SummitBackgroundManager`: 0 = idle, 1 = post-takeover wait (fade / launch
    /// delay / CS07), 2 = first ascent loop (`CubeInOut` lerp + `ShakeVector`),
    /// 3 = second ascent loop (`SineIn` lerp), 4 = finished, player handed to
    /// `Player.SummitLaunch` / the room transition.
    pub ascend_phase: u8,
    /// Engine frames left until the first ascent-loop frame (phase 1 only).
    pub ascend_remaining: u16,
    /// Loop iteration index inside phase 2 (0..60) / phase 3 (0..30).
    pub ascend_step: u16,
    /// `from2` captured when the active loop began (`AscendManager.cs:322`, `:331`).
    pub ascend_from: Vec2,
    /// The `Calc.Random.ShakeVector()` result the game drew on this engine frame,
    /// exported by the trace as the append-only `shake` key. The ascent loop adds
    /// it to `Position` every frame (`AscendManager.cs:325`); the process-wide
    /// `Calc.Random` is time-seeded, so without the recorded value the offset is
    /// not recoverable. `None` on traces that predate the field.
    pub ascend_shake: Option<Vec2>,
    /// `ClutterSwitch.OnDashed` (`ClutterSwitch.cs:131-156`) evidence armed by the
    /// harness from the exported post-frame row (`StDummy` + `freezeTimer` 0.2 +
    /// resting collider). `move_axis_amount` consumes it inside `Player.OnCollideV`
    /// when a downward dash lands on the `colorSwitch` solid: `Celeste.Freeze(0.2f)`,
    /// `BePressed()`'s 10 px drop and the colour's `ClutterBlockBase.Deactivate`.
    pub clutter_press_pending: Option<Rect>,
    /// Index into the runtime `Map::solids` of the `ClutterSwitch` solid the
    /// harness armed with `Simulator::press_clutter_switch`, so `OnCollideV` can
    /// drop that exact runtime rectangle (whose `y` may already be sunk by
    /// `ClutterSwitch.Update`) instead of searching for the entity's original
    /// editor position.
    pub clutter_press_solid: Option<usize>,
    /// Index into `Map::solids` of the `ClutterSwitch` solid `OnDashed`'s
    /// `BePressed()` dropped during this step; `advance_clutter_switches` folds
    /// it into the switch's `pressed`/`atY` state after `Player.Update`.
    pub clutter_pressed_solid: Option<usize>,
    /// Colour whose `ClutterBlockBase` solids the collision pass deactivated; the
    /// `Simulator::step` wrapper folds it into `clutter_cleared`.
    pub clutter_cleared_pending: Option<u8>,
    pub temple_fall_landed: bool,
    pub temple_fall_wait_frames: u8,
    pub reflection_fall_phase: u8,
    pub reflection_fall_frames: u16,
    pub reflection_fall_wait_timer: f32,
    pub ignore_jump_thrus: bool,
    pub launched: bool,
    /// Program counter of the active `Player.Intro*` callback coroutine
    /// (`IntroWalkCoroutine`, `IntroJumpCoroutine`, `IntroWakeUpCoroutine`,
    /// `IntroThinkForABitCoroutine`) or of `IntroRespawnBegin`'s tween.
    /// `0` means "not reconstructed yet".
    pub intro_phase: u8,
    /// Remaining `Monocle.Coroutine.waitTimer` of the active intro phase, or
    /// the elapsed `Monocle.Tween.Timer` of `IntroRespawnBegin`.
    pub intro_timer: f32,
    /// Coroutine-local scratch: the `Vector2 start` captured by
    /// `IntroWalkCoroutine`/`IntroJumpCoroutine`, and the `float target` of
    /// `IntroThinkForABitCoroutine` (stored in `.x`).
    pub intro_start: Vec2,
    /// `Monocle.Sprite.animationTimer` while `IntroWakeUpCoroutine` waits on
    /// `Sprite.PlayRoutine("wakeUp")`.
    pub intro_sprite_timer: f32,
    /// `Monocle.Sprite.CurrentAnimationFrame` of that same `wakeUp` routine.
    pub intro_sprite_frame: u8,
    /// Set once `intro_phase` has been reconstructed. A trace-replayed
    /// snapshot is a post-`Player.Update` capture of the state's second
    /// update, so the phase may only be derived once.
    pub intro_phase_ready: bool,
    /// Monocle-style sub-pixel remainder required for deterministic axis movement.
    pub movement_remainder: Vec2,
    /// `Level.Paused` pause-menu overlay open (`Level.Pause`, `Level.cs:2141`): while
    /// true `Level.Update` takes the `FrozenOrPaused` branch, which updates only
    /// `Tags.PauseUpdate` entities (the `TextMenu`) and never calls `Player.Update`.
    pub pause_menu_open: bool,
    /// `TextMenu.Selection` in the pause menu: 0 = Resume, 1 = Retry.
    pub pause_menu_selection: u8,
    /// Previous frame's `Input.MoveY`, used for the `Input.MenuDown`/`MenuUp` press edge.
    pub pause_menu_move_y: i8,
    /// Frames left in the pause-menu Retry reload gap: `Level.Retry` calls
    /// `player.Die(Vector2.Zero, evenIfInvincible: true)` and installs the corpse as
    /// `Level.RetryPlayerCorpse`; `RetryPlayerCorpse.Update()` -> `End` ->
    /// `DoScreenWipe(false, Reload)` -> `Reload` -> `LoadLevel(Respawn)` yields a
    /// fresh `StIntroRespawn` Player. Zero means no retry is pending.
    pub retry_timer: u16,
}

impl Default for PlayerSnapshot {
    fn default() -> Self {
        Self {
            pos: Vec2::default(),
            speed: Vec2::default(),
            state: PlayerState::Normal,
            previous_state: PlayerState::Normal,
            facing: default_facing(),
            dashes: default_dashes(),
            max_dashes: default_dashes(),
            no_refills: false,
            stamina: default_stamina(),
            on_ground: false,
            player_on_ground: false,
            player_on_ground_initialized: false,
            ducking: false,
            was_ducking: false,
            hold_cannot_duck: false,
            can_dream_dash: false,
            dead: false,
            death_freeze_pending: false,
            respawn_frames: 0,
            current_room_bounds: None,
            transition_room_bounds: None,
            transition_direction: Vec2::default(),
            transition_target: Vec2::default(),
            transition_timer: 0.0,
            post_transition_normal_updates: 0,
            camera: Vec2::default(),
            camera_initialized: false,
            camera_anchor: Vec2::default(),
            camera_anchor_lerp: Vec2::default(),
            camera_anchor_ignore_x: false,
            camera_anchor_ignore_y: false,
            camera_triggers_inside: vec![],
            camera_offset: Vec2::default(),
            camera_offset_triggers_inside: vec![],
            force_camera_update: false,
            core_mode: CoreMode::None,
            in_space: false,
            just_respawned: false,
            dash_dir: Vec2::default(),
            last_aim: Vec2::new(1.0, 0.0),
            before_dash_speed: Vec2::default(),
            demo_dashed: false,
            dash_started_on_ground: false,
            dash_end_pending: false,
            dash_events_called: false,
            dash_swap_cancel: Vec2::new(1.0, 1.0),
            dash_attack_timer: 0.0,
            dash_cooldown_timer: 0.0,
            dash_refill_cooldown_timer: 0.0,
            freeze_timer: 0.0,
            time_rate: 1.0,
            frame_delta_time: default_frame_delta_time(),
            state_timer: 0.0,
            boost_target: Vec2::default(),
            boost_red: false,
            last_booster_target: Vec2::default(),
            booster_reuse_timer: 0.0,
            booster_boosting: false,
            booster_dash_event_consumed: false,
            booster_timers: Vec::new(),
            active_booster_index: None,
            wind: Vec2::default(),
            wind_target: Vec2::default(),
            no_wind_timer: 0.0,
            wind_moved_up: false,
            wall_slide_timer: 1.2,
            wall_slide_dir: 0,
            jump_grace_timer: 0.0,
            jump_buffer_timer: 0.0,
            dash_buffer_timer: 0.0,
            crouch_dash_buffer_timer: 0.0,
            auto_jump: false,
            auto_jump_timer: 0.0,
            var_jump_timer: 0.0,
            var_jump_speed: 0.0,
            max_fall: 160.0,
            move_x: 0,
            raw_input_move_x: 0,
            climb_trigger_dir: 0,
            force_move_x: 0,
            force_move_x_timer: 0.0,
            neutral_wall_jump_friction_delay: 0,
            wall_speed_retention_timer: 0.0,
            wall_speed_retained: 0.0,
            wall_boost_timer: 0.0,
            wall_boost_dir: 0,
            hop_wait_x: 0,
            hop_wait_x_speed: 0.0,
            current_lift_speed: Vec2::default(),
            last_lift_speed: Vec2::default(),
            lift_speed_timer: 0.0,
            moving_solid_time: 0.0,
            scene_time_active: 0.0,
            cassette_manager: CassetteManagerSnapshot::default(),
    cassette_blocks: vec![],
    cassettes: vec![],
            spinners: vec![],
            bumpers: vec![],
            lookouts: vec![],
            zip_movers: vec![],
            bounce_blocks: vec![],
            move_blocks: vec![],
            theo_crystals: vec![],
            heart_gems: vec![],
            summit_gems: vec![],
            rising_lavas: vec![],
            sandwich_lavas: vec![],
            gliders: vec![],
            clouds: vec![],
            seekers: vec![],
            player_seeker: None,
            puffers: Vec::new(),
            fireballs: Vec::new(),
            snowballs: vec![],
            snowball_triggered: false,
            temple_gates: vec![],
            core_mode_toggle_cooldowns: vec![],
            refills: vec![],
            falling_blocks: vec![],
            exit_blocks: vec![],
            invisible_barriers: vec![],
            killboxes: vec![],
            crush_blocks: vec![],
            dash_blocks: vec![],
            lightning_boxes: vec![],
            oshiros: vec![],
            oshiro_triggers_fired: vec![],
            oshiro_spawn_queue: vec![],
            player_depth: 0,
            pending_refill_freeze: false,
            holding_theo: None,
            holding_glider: None,
            min_hold_timer: 0.0,
            pickup_old_speed: Vec2::default(),
            pickup_old_var_jump_timer: 0.0,
            pickup_timer: 0.0,
            climb_no_move_timer: 0.0,
            wall_boosting: false,
            last_climb_move: 0,
            dream_dash_can_end_timer: 0.0,
            launch_approach_x: None,
            summit_launch_target_x: 0.0,
            summit_launch_particle_timer: 0.0,
            star_fly_timer: 0.0,
            star_fly_transforming: false,
            star_fly_transform_frames: 0,
            star_fly_coroutine_wait: 0.0,
            star_fly_speed_lerp: 0.0,
            star_fly_last_dir: Vec2::default(),
            cassette_fly_lerp: 0.0,
            cassette_fly_wait: 0.0,
            cassette_fly_stage: 0,
            cassette_fly_begin: Vec2::default(),
            cassette_fly_end: Vec2::default(),
            cassette_fly_control: Vec2::default(),
            last_feather_target: Vec2::default(),
            feather_reuse_timer: 0.0,
            last_bumper_target: Vec2::default(),
            bumper_reuse_timer: 0.0,
            player_before_bumpers: false,
            wind_after_player: false,
            heart_gems_before_player: false,
            summit_gems_before_player: false,
            heart_gem_doors: vec![],
            heart_gem_door_targets: vec![],
            strawberry_picked_mask: 0,
            carried_strawberries: 0,
            strawberry_follow_delay_timer: 0.0,
            strawberry_collect_timer: 0.0,
            strawberry_collect_index: 0,
            strawberry_collect_reset_timer: 0.0,
            star_fly_hitbox_preserved: false,
            last_bounce_target: Vec2::default(),
            bounce_reuse_timer: 0.0,
            pending_bounce_from_y: None,
            pending_floaty_dash: None,
            pending_removed_freeze_timer: 0.0,
            explode_launch_boost_timer: 0.0,
            explode_launch_boost_speed: 0.0,
            glider_boost_timer: 0.0,
            glider_boost_dir: Vec2::default(),
            badeline_boost_active: false,
            badeline_boost_final: false,
            badeline_boost_phase: 0,
            badeline_boost_frame: 0,
            badeline_boost_start: Vec2::default(),
            badeline_boost_target: Vec2::default(),
            last_badeline_boost_target: Vec2::default(),
            badeline_boost_entity_origin: Vec2::default(),
            badeline_boost_current_position: Vec2::default(),
            badeline_boost_relocation_from: Vec2::default(),
            badeline_boost_relocation_to: Vec2::default(),
            badeline_boost_relocation_elapsed: 0.0,
            badeline_boost_relocation_duration: 0.0,
            badeline_boost_stage: 0,
            badeline_boost_relocating: false,
            badeline_boost_collidable: false,
        dummy_moving: false,
        hold_carry_y_offset: 0.0,
        carry_offset: Vec2::new(0.0, -12.0),
        carry_tween_begin: Vec2::default(),
        carry_anim: CarryAnim::Other,
        carry_anim_frame: 0,
        carry_anim_timer: 0.0,
        carry_anim_playing: false,
        carry_anim_anchored: false,
        carry_anim_anchor_pending: false,
        sprite_scale_y: 1.0,
        sprite_rate: 1.0,
            dummy_gravity: true,
            dummy_friction: true,
            dummy_maxspeed: true,
            ascend_phase: 0,
            ascend_remaining: 0,
            ascend_step: 0,
            ascend_from: Vec2::default(),
            ascend_shake: None,
            clutter_press_pending: None,
            clutter_press_solid: None,
            clutter_pressed_solid: None,
            clutter_cleared_pending: None,
            temple_fall_landed: false,
            temple_fall_wait_frames: 0,
            reflection_fall_phase: 0,
            reflection_fall_frames: 0,
            reflection_fall_wait_timer: 0.0,
            ignore_jump_thrus: false,
            launched: false,
            intro_phase: 0,
            intro_timer: 0.0,
            intro_start: Vec2::default(),
            intro_sprite_timer: 0.0,
            intro_sprite_frame: 0,
            intro_phase_ready: false,
            movement_remainder: Vec2::default(),
            pause_menu_open: false,
            pause_menu_selection: 0,
            pause_menu_move_y: 0,
            retry_timer: 0,
        }
    }
}
