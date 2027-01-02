// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — THE PAGE IS ALWAYS FETCHED FRESH (JB's word 2026-12-31 (“yes, build those two”)): the Console page is sent with cache-control: no-store · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W200 (2026-12-24): the Monitor door serves the held reading to a knock that asks for it (`?held=1`) · 2026-12-24
// Amended: Claude Fable 5.2 (claude-fable-5-2) — W200 (JB's word 2026-12-24: the Monitor stood blank 7 to 10 s after every restart): the kernel takes the first gateway reading itself at light; the harness door never reads the gateway on a person's knock unless asked with `?now=1` · 2026-12-24
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W196 (JB's walk of SPEC-A5-01 Part 3): at the retire door everyone who is not the owner hears the owner-only words; the general refusal at the experiment and agent doors is plain · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5a · A5b: the detections doors, the probation door, removal the owner's alone · 2026-12-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp3: THE POOL at every door (`ground` borrows a line) · THE CLOCK middleware · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the loops: the schedule and intent loops as tasks · /monitor · /schedules · /harness · /intentions/stop|restart · 2026-09-23
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp5, memory and the export · 2026-09-24
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch walk #13 cures: W51 a roll is a fact the feed carries · W52 the digest in the human's zone · THE GUIDE door · 2026-09-24
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp6, the bodies' seam: the crew spawned and governed · /delta · /bodies · the Stable's doors · the shelf's doors · the harness over the rail · the keepers' beats · 2026-09-24
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp7, cells: the cell — the home at light · the /world door · 2026-09-25
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8, the profile doors (W58) · 2026-09-26
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp2: the fact door `/fact/<message_id>` · the presence sweep's loop · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: POISON-PARKING — the dispatcher parks a poison with its evidence and HOLDS at it until a person advances it · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the perf cure before sp2 (JB's word 2026-09-29): the RETENTION beat (hourly, one kernel) · 2026-09-29
// Amended: Claude Fable 5.1 (claude-fable-5-1) — W91 THE BENCH SWEEP: the bench beat · 2026-10-02
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: `GET /levels` · `GET /levels/context` · `POST /levels/open` (held at L2) · the manifest's levels declared at light · the mode said at light · 2026-10-05
// Amended: Claude Fable 5.1 (claude-fable-5-1) — THE GROUND CONNECTIONS CURE (JB's word 2026-10-08): the kernel's beats borrow from ONE private two-line pool instead of each holding a connection for life; the doors' pool sheds idle lines; the relay and the dispatcher name theirs · 2026-10-08
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A0b (canon 0012 §3a): the device doors (`/devices…`), `/confirm/begin`, a device's signature at `/confirm`, `/approvals` · 2026-12-20
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A2 THE ORIGIN LAW (canon 0012 §5): `/proof` says the law's setting · 2026-12-21
//! The Rust bridge — the doors and the feed of `orreth_spine.glass` +
//! `bridgefeed` on axum, lit in SHADOW on :4601 beside the Python Bridge on
//! :4600, both on one ground. It serves the SAME page (`spine/glass/index.html`
//! read from disk — `ORRETH_GLASS`, else the crate's `../../../../spine/glass/
//! index.html`), the same JSON shapes and status codes at every door it has
//! ported, and the same SSE feed (`/feed`: `id: <rev>` + `data: <notice>`,
//! `event: resync` when the gap outlived the ring, `: keepalive` every 15 s),
//! so the one page works unchanged against either port. Since P7 sp6 it SEATS
//! THE CREW: every seat of `spine/crew.v0.json` spawned as its own Python
//! process (`orreth_spine.body`), governed — restarted, parked, stopped whole
//! — by [`crate::bodies`]; `SPINE_BODIES=none` leaves the seats to the Python
//! Bridge beside it. It relays, it dispatches, it feeds, it answers — and
//! since P7 sp4 it BEATS: the scheduler's tick and
//! the intent rail's turn run as standing tasks, each beat CLAIMED on the
//! ground first (`beat` — the loops' shadow law), so two kernels on one world
//! never tick or turn it at once. The kernel's Resiliency intention is
//! declared at boot (once per world; one at rest stays at rest).
//!
//! Doors ported: `GET /` · `/feed` · `/health` · `/ask/<id>` · `/asks` ·
//! `/residents` · `/crew` · `/sessions` · `/session/<id>` · `/proof` ·
//! `/analyzer[?origin=]` · `/services[?kind=]` · `/intentions` · `/markers`
//! · `/markers/kinds` · `/monitor` · `/schedules/<runner>` · `/harness` ·
//! `/shadow` (Rust-only: the dispatcher's meter); `POST /ask` · `/confirm` ·
//! `/enroll` · `/enroll/confirm` · `/sessions` · `/schedules` ·
//! `/schedules/rest` · `/intentions/stop` · `/intentions/restart`; P7 sp6:
//! `POST /harness/run` · `/harness/ab` (the run over the rail) · `/delta` (a
//! body's words as they form) · `GET /bodies` · `POST /bodies/restart` · the
//! Stable's `/minds…` · the shelf's `POST /services…`. Every other door
//! answers 404 with no body, as the Python handler does.
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 row 3, THE GATE (a): the seat read at every door by a tower layer — the person from the token, never the body; the origin closed; the knock ceiling per person; the seat doors · 2026-09-26
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 walk #19, W71: the shelf's restore door routes every kind through restore_mind — one restore law · 2026-09-27
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass sp2 (W86 · W87): `POST /watches/rest` · `POST /peers/forget` — the governing word checked INSIDE the handler (`seat.rs`'s door table untouched, rule 9); `/asks/stop` reaches a local ask · 2026-09-29
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — `GET /pace` · `POST /pace` · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — the ask door's front desk, `GET /intakes`, `POST /intakes/answer`, the beat's turn · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — `GET /plans` (the plan page) · `POST /plans/again`; plans in the making move on the kernel's beat · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — `POST /plans/approve` · `POST /plans/refuse` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"): each objective to its agent, and the live picture — the beat hands out and follows objectives (`delivery_live::turn`); `GET /plans/picture` · `POST /plans/objective/again` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the beat follows gaps (`gaps_live::turn`); `GET /gaps` · `POST /gaps/send`; words on `POST /plans/objective/again` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"): CLOSE AND LEARN — the beat closes finished jobs (`closing_live::turn`); `GET /closes` · `GET /saved` · `POST /saved/keep` · `POST /saved/drop`; a form says which kept plan it could start from · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): `/saved/back` · `/saved/evolve` · `/saved/keep` answers 202 with the held question when much depends on the job · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the doors `POST /plans/check` and `POST /plans/accept` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): the door `POST /intakes/again` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): the owner's door passes the tools that were named · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the shelf's doors answer with the new strength; `/services/mcp` is held · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, SESSIONS PUT AWAY (JB's word 2027-01-01): the sessions door puts a session away, brings it back, and lists the put-away ones (`?away=1`) · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): `/drafts` carries each draft's try · POST `/plans/tries/stop` is the owner's stop for a running try · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the doors `GET /evolution/parked` · `POST /evolution/parked/wake` · `/evolution/parked/stop` · `/evolution/parked/park` · `POST /plans/better` · `POST /services/serves` · 2027-01-02

use crate::asks::{self, Submit, FEED_TOPICS};
use crate::bodies::{self, Bodies};
use crate::dispatcher::{self, Meter};
use crate::feed::{self, Feed};
use crate::gateway::Gateway;
use crate::ground::Ground;
use crate::harness;
use crate::intent::{read_words, ASK_KINDS};
use crate::intent_live::{self, Declare};
use crate::markers_live;
use crate::monitor;
use crate::outbox;
use crate::pool::{Line, Pool};
use crate::presence;
use crate::proof::one_face;
use crate::proof_live;
use crate::py::{python_str, truthy};
use crate::scheduler;
use crate::seat;
use crate::seat_live::{self, Seated};
use crate::services::KINDS as SERVICE_KINDS;
use crate::services_live;
use crate::sessions;
use crate::stable_live;
use crate::world::{RoadError, World};
use crate::{desk, desk_live};
use axum::body::Bytes;
use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Extension;
use axum::Router;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

/// re-base sp2 (2026-09-29): the Rust kernel is THE door on :4600; the Python reference lights on :4601.
pub const PORT_DEFAULT: u16 = 4600;

/// The glass's path law: `ORRETH_GLASS`, else the one page beside the crate.
pub fn glass_path() -> PathBuf {
    std::env::var("ORRETH_GLASS")
        .ok()
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../spine/glass/index.html")
        })
}

/// What lights a bridge.
#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub world: World,
    pub glass: PathBuf,
    /// `SPINE_MASTERS` — comma-separated person DIDs declared at birth.
    pub masters: String,
    /// `SPINE_HUMAN_ZONE` — the ground's default human zone (the residents
    /// read it; the bridge only says it).
    pub human_zone: String,
    /// P7 sp6: does this kernel seat the crew (`SPINE_BODIES`, default crew; `none` beside the Python Bridge)?
    pub bodies: bool,
    /// Tests only: the bodies mint ephemeral selves (`SPINE_BODY_EPHEMERAL`).
    pub ephemeral: bool,
    /// The spine home (`ORRETH_SPINE`, else beside the crate) — the crew manifest, the templates, the golden sets.
    pub spine: PathBuf,
    /// P7 sp7: the cell this kernel IS (`SPINE_CELL`, else `local`) — the universe's home.
    pub cell: String,
    /// P7 sp7: the peers this cell names (`SPINE_PEERS`: `name=door,…`).
    pub peers: Vec<crate::cells::Peer>,
    /// The kernel self's seed directory (`None`: `SPINE_KERNEL_HOME`, else `ORRETH_HOME/kernel`) — a proof stands two kernels in one process.
    pub kernel_home: Option<PathBuf>,
}

impl Config {
    /// The dials: `SPINE_BRIDGE_PORT` (4600) and the world's.
    pub fn from_env() -> Config {
        Config {
            port: std::env::var("SPINE_BRIDGE_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(PORT_DEFAULT),
            world: World::from_env(),
            glass: glass_path(),
            masters: std::env::var("SPINE_MASTERS").unwrap_or_default(),
            human_zone: std::env::var("SPINE_HUMAN_ZONE")
                .ok()
                .filter(|z| !z.is_empty())
                .unwrap_or_else(|| "America/Denver".into()),
            bodies: bodies::wanted(),
            ephemeral: std::env::var("SPINE_BODY_EPHEMERAL")
                .ok()
                .is_some_and(|v| !v.is_empty()),
            spine: bodies::spine_dir(),
            cell: crate::cells_live::cell_here(),
            peers: crate::cells::peers_from(std::env::var("SPINE_PEERS").ok().as_deref()),
            kernel_home: None,
        }
    }
}

struct App {
    cfg: Config,
    kernel: crate::kernel_self::KernelSelf, // P7 sp5: the kernel's own self — the export's signer
    cell: String,                           // P7 sp7: the cell this kernel IS — the universe's home
    seam: Arc<crate::seam::Seam>,           // P7 sp7: the seam to the peers this cell names
    feed: Arc<Feed>,
    meter: Arc<Meter>,
    group: String,
    port: u16,
    bodies: Option<Arc<Bodies>>, // P7 sp6: the crew this kernel seats and governs
    gateway: Gateway,            // THE GATEWAY's doors from the kernel's side
    templates: HashMap<String, Value>, // the seats' templates by body name (the crew card's LLM line)
    gate: seat_live::Ceilings, // P7 sp8 row 3: the knock ceiling at every door (per person · per address)
    pool: Arc<Pool>, // row 4, panel sp3: THE POOL — the doors' lines to the ground, borrowed per knock
    lit_at: String, // JB's ask 2026-09-28: the version whisper — when this kernel was lit, said by the health door
    schema: crate::ground::Migration, // re-base sp1 (lock 2): what the birth found on the ground and what it did
    gateway_checks: GatewayReading, // THE HARNESS DOOR CURE (2026-10-09): the keeper's reading of the two gateway checks
    gateway_reading_busy: Arc<AtomicBool>, // W200: one first reading at a time, however many knock
}

/// The Stable keeper's reading of the two gateway checks: when it was read, and the two verdicts.
type GatewayReading = Arc<tokio::sync::RwLock<Option<(std::time::SystemTime, Vec<Value>)>>>;

/// Refresh the keeper's reading (the beat's hand; the door's first knock when nothing is read yet).
async fn refresh_gateway_checks(g: &Ground, w: &World, gw: &Gateway, slot: &GatewayReading) -> Result<Vec<Value>, RoadError> {
    let checks = harness::gateway_checks(g, &w.scope, gw).await?;
    *slot.write().await = Some((std::time::SystemTime::now(), checks.clone()));
    Ok(checks)
}

/// W200: the first reading of the two gateway checks after the kernel starts, taken by the kernel in the
/// background, one at a time however many knock. It waits a little for the gateway to answer first, so a
/// gateway that is still starting is not written down as dark for the next ten minutes.
fn first_gateway_reading(app: &Arc<App>) {
    if app.gateway_reading_busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tokio::spawn(async move {
        for _ in 0..15 {
            if app.gateway.ready().await {
                break;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        match app.pool.borrow().await {
            Ok(g) => {
                if let Err(e) = refresh_gateway_checks(&g, &app.cfg.world, &app.gateway, &app.gateway_checks).await {
                    eprintln!("the first reading of the gateway checks stumbled: {e}");
                }
            }
            Err(e) => eprintln!("the first reading of the gateway checks could not reach the ground: {e}"),
        }
        app.gateway_reading_busy.store(false, Ordering::SeqCst);
    });
}

/// A lit bridge: its port, its readiness, its meter, and its stop.
pub struct Lit {
    pub port: u16,
    pub group: String,
    pub stop: Arc<AtomicBool>,
    pub dispatcher_ready: Arc<AtomicBool>,
    pub feed_ready: Arc<AtomicBool>,
    pub meter: Arc<Meter>,
    pub feed: Arc<Feed>,
    /// P7 sp6: the crew this kernel seats — `None` when it seats none.
    pub bodies: Option<Arc<Bodies>>,
    tasks: Vec<tokio::task::JoinHandle<()>>,
    kafka: String,
}

impl Lit {
    /// Both listeners hold assignments: the feed AND the dispatcher.
    pub async fn wait_ready(&self, timeout: Duration) -> bool {
        let deadline = tokio::time::Instant::now() + timeout;
        while tokio::time::Instant::now() < deadline {
            if self.feed_ready.load(Ordering::Relaxed)
                && self.dispatcher_ready.load(Ordering::Relaxed)
            {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    /// Stopped whole: the bodies first (SIGINT, a bounded wait), then the
    /// flag, then every task joined (bounded).
    pub async fn stop(self) {
        if let Some(b) = &self.bodies {
            b.stop().await;
        }
        self.stop.store(true, Ordering::Relaxed);
        for t in self.tasks {
            let _ = tokio::time::timeout(Duration::from_secs(15), t).await;
        }
        // the perf cure (2026-09-29): the group-per-life law leaves no ghost — this life's groups go with it
        let feed_group = format!("glass-feed-{}", self.port);
        let _ = tokio::time::timeout(
            Duration::from_secs(10),
            crate::events::delete_groups(&self.kafka, &[self.group.as_str(), feed_group.as_str()]),
        )
        .await;
    }
}

/// Light the bridge: the ground ensured at birth, the kinds and the masters
/// seeded, the door bound, then the relay · the dispatcher · the feed as
/// standing tasks. `port` 0 picks a free one (tests).
pub async fn light(cfg: Config) -> Result<Lit, RoadError> {
    let w = cfg.world.clone();
    let mut g = Ground::connect_as(&w.pg_dsn, "orrethd light").await?;
    let schema = g.ensure_all().await?; // THE MIGRATOR: one writer; the rest wait and verify
    eprintln!("  [kernel] {}", schema.words());
    markers_live::seed(&g, &w.scope).await?;
    let masters = proof_live::seed_masters(&mut g, &w, &cfg.masters).await?;
    if !masters.is_empty() {
        eprintln!(
            "masters declared from SPINE_MASTERS: {}",
            masters.join(", ")
        );
    }
    // re-base sp2: `SPINE_BIND` — loopback on the host (the door is the person's own machine's);
    // `0.0.0.0` in the kernel's box, so the published port reaches it (found at the box's first light:
    // healthy inside, unreachable from the host).
    let bind = std::env::var("SPINE_BIND")
        .ok()
        .filter(|b| !b.trim().is_empty())
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let listener = tokio::net::TcpListener::bind((bind.as_str(), cfg.port))
        .await
        .map_err(|e| {
            RoadError::Refused(format!("the door could not bind {bind}:{} — {e}", cfg.port))
        })?;
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(cfg.port);
    let stop = Arc::new(AtomicBool::new(false));
    let dispatcher_ready = Arc::new(AtomicBool::new(false));
    let feed_ready = Arc::new(AtomicBool::new(false));
    let feed = Arc::new(Feed::new(1024));
    let meter = Arc::new(Meter::default());
    let group = dispatcher::group_per_life();
    let kernel_home = cfg
        .kernel_home
        .clone()
        .unwrap_or_else(crate::kernel_self::KernelSelf::home);
    let kernel = match crate::kernel_self::KernelSelf::load(&kernel_home) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("the kernel's self could not be read ({e}) — an ephemeral self this life");
            crate::kernel_self::KernelSelf::ephemeral()
        }
    };
    let gateway = Gateway::from_env();
    // P7 sp7: THE CELL — the universe's home settled at light, said once as a fact; a kernel of
    // another cell may not light over a universe homed here (the fencing law at the door)
    let cell = cfg.cell.clone();
    let home = crate::cells_live::home(
        &mut g,
        &w.scope,
        &cell,
        &kernel.did(),
        &format!("http://127.0.0.1:{port}"),
    )
    .await?;
    eprintln!(
        "{} stands in cell {cell} at epoch {} — kept by {} · mode {}",
        w.scope,
        home["epoch"],
        kernel.did(),
        home["mode"].as_str().unwrap_or("dev")
    );
    // Phase 8 sp1, THE PATH: the crew manifest's floors and rooms stand before the crew is
    // seated on them — declared at light, in the universe's mode unless a tighter one is asked
    if let Ok(doc) = bodies::manifest(&cfg.spine) {
        for lv in crate::levels_live::declare(&mut g, &w.scope, &doc).await? {
            eprintln!(
                "  [levels] {} declared by the crew manifest ({})",
                lv["words"].as_str().unwrap_or_default(),
                lv["mode"].as_str().unwrap_or_default()
            );
        }
    }
    // P7 sp7: THE SEAM — signed by this kernel's self; the peers this cell names
    let seam = Arc::new(crate::seam::Seam::new(
        &cell,
        cfg.peers.clone(),
        kernel.clone(),
        &format!("http://127.0.0.1:{port}"),
        w.clone(),
        &cfg.human_zone,
    ));
    if !cfg.peers.is_empty() {
        eprintln!(
            "cell {cell} names its peers: {}",
            cfg.peers
                .iter()
                .map(|p| format!("{} at {}", p.cell, p.door))
                .collect::<Vec<_>>()
                .join(" · ")
        );
    }
    // P7 sp6: THE CREW — every seat a process this kernel spawns and governs
    let bodies_arc: Option<Arc<Bodies>> = if cfg.bodies {
        let seats = bodies::crew(&cfg.spine)?;
        Some(Bodies::new(
            seats,
            cfg.spine.clone(),
            w.clone(),
            format!("http://127.0.0.1:{port}"),
            cfg.ephemeral,
        ))
    } else {
        None
    };
    // the seats' templates by name — read from the one manifest whether or not this kernel
    // spawns the crew, so the crew card's LLM line reads the same on both doors (rule 7)
    let templates = match &bodies_arc {
        Some(b) => b.templates(),
        None => bodies::crew(&cfg.spine)
            .map(|seats| {
                seats
                    .into_iter()
                    .map(|s| {
                        let worn = s.worn(); // W155: a binding's mind in place of the template's
                        (s.name, worn)
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };
    // THE GROUND CONNECTIONS CURE (2026-10-08): the doors' pool (shed when idle) and THE BEATS' POOL —
    // two lines at most, borrowed per beat by every standing loop below (the scheduler, the presence
    // sweep, retention, the Workshop's beats, the bench sweep, the intent rail, the keepers) where
    // each used to hold a connection for its whole life. The relay and the dispatcher keep their own
    // standing lines (they block on the rails). An idle kernel holds four lines; a lit crew adds none.
    let door_pool = Pool::new(&w.pg_dsn, crate::pool::ceiling_from_env());
    let beats = Pool::private(&w.pg_dsn, crate::pool::BEATS_CEILING, "orrethd beat");
    let gateway_reading: GatewayReading = Arc::new(tokio::sync::RwLock::new(None));
    let app = Arc::new(App {
        cfg: cfg.clone(),
        kernel,
        cell,
        seam: seam.clone(),
        feed: feed.clone(),
        meter: meter.clone(),
        group: group.clone(),
        port,
        bodies: bodies_arc.clone(),
        gateway: gateway.clone(),
        templates,
        gate: seat_live::Ceilings::new(),
        pool: door_pool.clone(),
        lit_at: crate::envelope::now_iso(),
        schema,
        gateway_checks: gateway_reading.clone(),
        gateway_reading_busy: Arc::new(AtomicBool::new(false)),
    });
    first_gateway_reading(&app); // W200: taken at light, so the first person to open the Monitor does not wait for it
    let mut tasks = Vec::new();
    // the crew: the benches swept, the boot rite once, the kernel's duties declared, then every seat spawned
    if let Some(b) = bodies_arc.clone() {
        let (w2, stop2, gw2) = (w.clone(), stop.clone(), gateway.clone());
        tasks.push(tokio::spawn(async move {
            if let Err(e) = b.sweep_benches().await {
                eprintln!("the benches could not be swept: {e}");
            }
            if stop2.load(Ordering::Relaxed) {
                return;
            }
            // P7 sp8 row 2: the rite is this kernel's own — no Python is spawned to seed the shelf
            let ready = gw2.ready().await;
            if let Err(e) = b.seed_shelf(if ready { Some(&gw2) } else { None }).await {
                eprintln!("the boot rite could not run: {e}");
            }
            match Ground::connect(&w2.pg_dsn).await {
                Ok(mut g) => match b.declare_duties(&mut g).await {
                    Ok(names) if !names.is_empty() => eprintln!(
                        "the kernel's harness duty declared for: {}",
                        names.join(", ")
                    ),
                    Ok(_) => {}
                    Err(e) => eprintln!("the kernel's duties could not be declared: {e}"),
                },
                Err(e) => eprintln!("the kernel's duties could not reach the ground: {e}"),
            }
            if !stop2.load(Ordering::Relaxed) {
                b.spawn_all();
                eprintln!(
                    "the crew is seated: {} bodies spawned as processes",
                    b.seats.len()
                );
                // Phase 8 sp4: the promoted agents' seats (`spine_body_seats`) — each active one a body of this
                // kernel, seated from the shelf's standing version of its template
                match Ground::connect(&w2.pg_dsn).await {
                    Ok(g) => match crate::experiments_live::seats(g.client(), &w2.scope, Some("active")).await {
                        Ok(seats) => {
                            for st in seats {
                                let name = st["name"].as_str().unwrap_or_default().to_string();
                                let at = st["at_path"].as_str().unwrap_or_default().to_string();
                                let sn = st["template"].as_str().unwrap_or_default().to_string();
                                match crate::services_live::get(g.client(), &w2.scope, &sn).await {
                                    Ok(Some(row)) if row["state"] != json!("retired") => b.seat_agent(&name, &at, row["manifest"].clone()),
                                    Ok(_) => eprintln!("  [seats] {name}'s template {sn} is not standing on the shelf — not seated"),
                                    Err(e) => eprintln!("  [seats] {name} could not be seated: {e}"),
                                }
                            }
                        }
                        Err(e) => eprintln!("the promoted agents' seats could not be read: {e}"),
                    },
                    Err(e) => eprintln!("the promoted agents' seats could not reach the ground: {e}"),
                }
            }
        }));
        // the keepers' beats (P6.5 sp2 · sp3), on the kernel that holds the keepers' bodies
        let (w3, stop3, gw3, beats3, reading3) = (w.clone(), stop.clone(), gateway.clone(), beats.clone(), gateway_reading.clone());
        tasks.push(tokio::spawn(async move {
            let mut next_tool = tokio::time::Instant::now()
                + Duration::from_secs_f64(crate::mcp_live::tool_check_s());
            let mut next_mind =
                tokio::time::Instant::now() + Duration::from_secs_f64(stable_live::mind_check_s());
            while !stop3.load(Ordering::Relaxed) {
                sleep_unless_stopped(&stop3, Duration::from_secs(5)).await;
                if stop3.load(Ordering::Relaxed) {
                    break;
                }
                let now = tokio::time::Instant::now();
                if now >= next_tool {
                    next_tool = now + Duration::from_secs_f64(crate::mcp_live::tool_check_s());
                    keeper_beat(&beats3, &w3, "toolkeeper", None).await;
                }
                if now >= next_mind {
                    next_mind = now + Duration::from_secs_f64(stable_live::mind_check_s());
                    keeper_beat(&beats3, &w3, "stablekeeper", Some(&gw3)).await;
                    // THE HARNESS DOOR CURE: the two gateway checks are this beat's reading — the door serves it with its age
                    match beats3.borrow().await {
                        Ok(g) => {
                            if let Err(e) = refresh_gateway_checks(&g, &w3, &gw3, &reading3).await {
                                eprintln!("the keeper's reading of the gateway checks stumbled: {e}");
                            }
                        }
                        Err(e) => eprintln!("the keeper's reading could not reach the ground: {e}"),
                    }
                }
            }
        }));
    }
    // the relay
    {
        let (w, stop) = (w.clone(), stop.clone());
        tasks.push(tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                match Ground::connect_as(&w.pg_dsn, "orrethd relay").await {
                    Ok(g) => {
                        if let Err(e) = dispatcher::run_relay(&g, &w, stop.clone()).await {
                            eprintln!("the relay fell: {e}");
                        }
                    }
                    Err(e) => eprintln!("the relay could not reach the ground: {e}"),
                }
                if !stop.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
        }));
    }
    // the dispatcher — a group per life; stands again after a rail's refusal
    {
        let (w, stop, ready, meter, group) = (
            w.clone(),
            stop.clone(),
            dispatcher_ready.clone(),
            meter.clone(),
            group.clone(),
        );
        tasks.push(tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                match Ground::connect_as(&w.pg_dsn, "orrethd dispatcher").await {
                    Ok(mut g) => {
                        if let Err(e) = dispatcher::run_dispatcher(
                            &mut g,
                            &w,
                            &group,
                            stop.clone(),
                            ready.clone(),
                            meter.clone(),
                        )
                        .await
                        {
                            eprintln!("the dispatcher fell: {e}");
                        }
                    }
                    Err(e) => eprintln!("the dispatcher could not reach the ground: {e}"),
                }
                if !stop.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
        }));
    }
    // the feed
    {
        let (w, stop, ready, feed) = (w.clone(), stop.clone(), feed_ready.clone(), feed.clone());
        let group = format!("glass-feed-{port}");
        tasks.push(tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                if let Err(e) = feed::consume_rail(
                    feed.clone(),
                    &w,
                    &FEED_TOPICS,
                    &group,
                    stop.clone(),
                    ready.clone(),
                )
                .await
                {
                    eprintln!("the feed fell: {e}");
                }
                if !stop.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
        }));
    }
    // P7 sp7: the seam's beat — the peers greeted, what waits carried, the answers carried home
    {
        let (seam, stop, beats) = (seam.clone(), stop.clone(), beats.clone());
        tasks.push(tokio::spawn(async move {
            seam.run(&stop, beats).await;
        }));
    }
    // the scheduler's beat — every 5 s, claimed on the ground first, on a line borrowed from the beats' pool
    {
        let (w, stop, zone, beats) = (w.clone(), stop.clone(), cfg.human_zone.clone(), beats.clone());
        tasks.push(tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                match beats.borrow().await {
                    Ok(mut g) => {
                        if let Err(e) = scheduler::tick(&mut g, &w, &zone).await {
                            eprintln!("the scheduler's beat stumbled: {e}");
                        }
                    } // the line goes back here — a line whose connection ended is forgotten by the pool
                    Err(e) => eprintln!("the scheduler could not reach the ground: {e}"),
                }
                sleep_unless_stopped(&stop, Duration::from_secs(5)).await;
            }
        }));
    }
    // row 4, panel sp2: the presence sweep — every 5 s; a lease that lapses or is seated
    // again becomes a fact on the feed (the note lives on the ground: no beat claim needed,
    // two kernels race for the row and one wins it)
    // — and, the cure (2026-10-08), THE SHED on the same cadence: the doors' lines idle past
    // SPINE_POOL_IDLE_S are closed, so a kernel nobody knocks on holds no door lines
    {
        let (w, stop, beats, doors, idle) =
            (w.clone(), stop.clone(), beats.clone(), door_pool.clone(), crate::pool::idle_from_env());
        tasks.push(tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                match beats.borrow().await {
                    Ok(mut g) => {
                        if let Err(e) = presence::sweep(&mut g, &w).await {
                            eprintln!("the presence sweep stumbled: {e}");
                        }
                    }
                    Err(e) => eprintln!("the presence sweep could not reach the ground: {e}"),
                }
                doors.shed(idle);
                sleep_unless_stopped(&stop, Duration::from_secs(presence::SWEEP_S)).await;
            }
        }));
    }
    // RETENTION (the perf cure, 2026-09-29): once an hour, under the `retention` beat, the outbox's
    // published rows past the keep window are pruned — the relay's poll stays O(pending) by the
    // partial index, the table stays a queue's size, the fact door keeps its window
    {
        let (w, stop, beats) = (w.clone(), stop.clone(), beats.clone());
        tasks.push(tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                match beats.borrow().await {
                    Ok(g) => match crate::beat::try_beat(&g, &w.scope, "retention").await {
                        Ok(true) => {
                            match outbox::prune(&g, outbox::keep_days()).await {
                                Ok(n) if n > 0 => eprintln!(
                                    "  [kernel] retention: {n} published outbox rows older than {} days pruned",
                                    outbox::keep_days()
                                ),
                                Ok(_) => {}
                                Err(e) => eprintln!("the retention sweep stumbled: {e}"),
                            }
                            let _ = crate::beat::end_beat(&g, &w.scope, "retention").await;
                        }
                        Ok(false) => {}
                        Err(e) => eprintln!("the retention beat could not be claimed: {e}"),
                    },
                    Err(e) => eprintln!("the retention sweep could not reach the ground: {e}"),
                }
                sleep_unless_stopped(&stop, Duration::from_secs(3600)).await;
            }
        }));
    }
    // Phase 8 sp4 · sp5: THE WORKSHOP'S BEATS — one task, ONE connection, three cadences (a standing connection per
    // beat exhausted the ground beside a test suite): THE EXPERIMENT BEAT every 3 s under the `experiment` beat (the
    // trial life spawned, the current arm asked, the runs read, the reviewers asked, the proposal composed); THE GRADE
    // BEAT every minute under `grade` (the last hour's live replies handed to the grader under each reply's own marker);
    // THE PRUNE BEAT hourly under `prune` (the crafts nobody wears any more retired, never deleted, never at request time)
    {
        let (w, stop, seats_bodies, beats) = (w.clone(), stop.clone(), cfg.bodies, beats.clone());
        tasks.push(tokio::spawn(async move {
            let mut next_grade = tokio::time::Instant::now() + Duration::from_secs(20);
            let mut next_prune = tokio::time::Instant::now() + Duration::from_secs(60);
            let mut next_keycheck = tokio::time::Instant::now() + Duration::from_secs(15); // Phase 8 sp6: THE KEY-CHECK BEAT
            while !stop.load(Ordering::Relaxed) {
                match beats.borrow().await {
                    Ok(mut g) => {
                        loop {
                            // the experiment beat
                            match crate::beat::try_beat(&g, &w.scope, "experiment").await {
                                Ok(true) => {
                                    let spawn: Option<Box<crate::experiments_live::SpawnTrial>> = if seats_bodies {
                                        Some(Box::new(|exp: &Value| match bodies::handle() {
                                            Some(b) => b.spawn_trial(exp),
                                            None => Err("this kernel seats no bodies — the trial life cannot run here".into()),
                                        }))
                                    } else {
                                        None
                                    };
                                    match crate::experiments_live::beat(&mut g, &w, spawn.as_deref()).await {
                                        Ok(moved) => {
                                            for m in moved {
                                                eprintln!("  [experiment] {m}");
                                            }
                                        }
                                        Err(e) => eprintln!("the experiment beat stumbled: {e}"),
                                    }
                                    let _ = crate::beat::end_beat(&g, &w.scope, "experiment").await;
                                }
                                Ok(false) => {}
                                Err(e) => {
                                    eprintln!("the experiment beat could not be claimed: {e}");
                                    break;
                                }
                            }
                            let now = tokio::time::Instant::now();
                            if now >= next_grade {
                                next_grade = now + Duration::from_secs(crate::operating::GRADE_EVERY_S);
                                match crate::beat::try_beat(&g, &w.scope, "grade").await {
                                    Ok(true) => {
                                        match crate::operating_live::grade_beat(&mut g, &w).await {
                                            Ok(asked) => {
                                                for a in asked {
                                                    eprintln!("  [grade] {a}");
                                                }
                                            }
                                            Err(e) => eprintln!("the grade beat stumbled: {e}"),
                                        }
                                        // W184: a thumb's words go to the security agent before any agent reads them
                                        match crate::operating_live::review_beat(&mut g, &w).await {
                                            Ok(asked) => {
                                                for a in asked {
                                                    eprintln!("  [review] {a}");
                                                }
                                            }
                                            Err(e) => eprintln!("the review beat stumbled: {e}"),
                                        }
                                        let _ = crate::beat::end_beat(&g, &w.scope, "grade").await;
                                    }
                                    Ok(false) => {}
                                    Err(e) => {
                                        eprintln!("the grade beat could not be claimed: {e}");
                                        break;
                                    }
                                }
                            }
                            if now >= next_keycheck {
                                // Phase 8 sp6: THE KEY-CHECK BEAT under `keycheck` — every seated body asked on the cadence to prove
                                // who and what it is; the proofs verified; the cadence is the dial's (SPINE_KEYCHECK_S, 0 = off)
                                next_keycheck = now + Duration::from_secs(crate::chips::KEYCHECK_EVERY_S);
                                match crate::beat::try_beat(&g, &w.scope, "keycheck").await {
                                    Ok(true) => {
                                        match crate::chips_live::beat(&mut g, &w, true).await {
                                            Ok(moved) => {
                                                for m in moved {
                                                    eprintln!("  [keycheck] {m}");
                                                }
                                            }
                                            Err(e) => eprintln!("the key-check beat stumbled: {e}"),
                                        }
                                        let _ = crate::beat::end_beat(&g, &w.scope, "keycheck").await;
                                    }
                                    Ok(false) => {}
                                    Err(e) => {
                                        eprintln!("the key-check beat could not be claimed: {e}");
                                        break;
                                    }
                                }
                            }
                            if now >= next_prune {
                                next_prune = now + Duration::from_secs(crate::experiments::PRUNE_EVERY_S);
                                match crate::beat::try_beat(&g, &w.scope, "prune").await {
                                    Ok(true) => {
                                        match crate::experiments_live::prune(&mut g, &w).await {
                                            Ok(pruned) => {
                                                for pr in pruned {
                                                    eprintln!("  [prune] {}: {}", pr["component"].as_str().unwrap_or_default(), pr["words"].as_str().unwrap_or_default());
                                                }
                                            }
                                            Err(e) => eprintln!("the prune beat stumbled: {e}"),
                                        }
                                        let _ = crate::beat::end_beat(&g, &w.scope, "prune").await;
                                    }
                                    Ok(false) => {}
                                    Err(e) => {
                                        eprintln!("the prune beat could not be claimed: {e}");
                                        break;
                                    }
                                }
                            }
                            break; // one pass per borrowed line; the line goes back before the rest
                        }
                    }
                    Err(e) => eprintln!("the Workshop's beats could not reach the ground: {e}"),
                }
                sleep_unless_stopped(&stop, Duration::from_secs(3)).await;
            }
        }));
    }
    // THE BENCH SWEEP (W91, 2026-10-02): every 30 s under the `bench` beat, an ask left `received`
    // past SPINE_BENCH_SWEEP_S with no body serving it is dispatched again once, then rested with
    // words — no ask waits for days again
    {
        let (w, stop, beats) = (w.clone(), stop.clone(), beats.clone());
        tasks.push(tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                match beats.borrow().await {
                    Ok(mut g) => match crate::beat::try_beat(&g, &w.scope, "bench").await {
                        Ok(true) => {
                            if let Err(e) =
                                crate::bench::sweep(&mut g, &w, crate::bench::sweep_after()).await
                            {
                                eprintln!("the bench sweep stumbled: {e}");
                            }
                            let _ = crate::beat::end_beat(&g, &w.scope, "bench").await;
                        }
                        Ok(false) => {}
                        Err(e) => eprintln!("the bench beat could not be claimed: {e}"),
                    },
                    Err(e) => eprintln!("the bench sweep could not reach the ground: {e}"),
                }
                sleep_unless_stopped(&stop, Duration::from_secs(30)).await;
            }
        }));
    }
    // the intent rail's beat — Resiliency declared at boot, then a turn every 3 s, each on a borrowed line
    {
        let (w, stop, beats) = (w.clone(), stop.clone(), beats.clone());
        let spine_home = cfg.spine.clone();
        tasks.push(tokio::spawn(async move {
            let mut declared = false;
            while !stop.load(Ordering::Relaxed) {
                match beats.borrow().await {
                    Ok(mut g) => {
                        if !declared {
                            // 0.3.0 A2b: this build's built-in list written before anything is rooted to it
                            if let Err(e) = crate::firstlight_live::sweep(&mut g, &w, &spine_home, true).await {
                                eprintln!("the built-in list could not be written at boot: {e}");
                            }
                        }
                        let r = crate::intent::resiliency();
                        for attempt in 0..20 {
                            if declared {
                                break;
                            }
                            match intent_live::declared(
                                &mut g,
                                &w,
                                Declare {
                                    words: r["words"].as_str().unwrap_or_default().into(),
                                    serves: r["serves"].as_str().unwrap_or_default().into(),
                                    kind: "kernel".into(),
                                    by: "the kernel".into(),
                                    interests: vec![crate::intent::WATCH_RED.into()],
                                    planner: "planner".into(),
                                    runner: Some("librarian".into()),
                                    every_s: None,
                                    gates: None,
                                    watches: None,
                                    ..Default::default()
                                },
                            )
                            .await
                            {
                                Ok(_) => {
                                    declared = true;
                                    // Phase 8 sp5: THE OPERATING STATE beside Resiliency, and the kernel's five watches
                                    if let Err(e) = crate::operating_live::intention_at_light(&mut g, &w).await {
                                        eprintln!("the Operating State could not be declared at boot: {e}");
                                    }
                                    match crate::operating_live::watches_at_light(&g, &w.scope).await {
                                        Ok(made) => {
                                            for n in made {
                                                if n == crate::operating::GROUND_WATCH {
                                                    // the cure (2026-10-08): the ground's watch, in its own words
                                                    if let Ok(c) = crate::monitor::connections_declared(&g).await {
                                                        eprintln!("  [operating] the kernel watches {n} >= {} (the ground's ceiling {} less its reserve {}; {} seats)",
                                                                  c.ceiling - c.reserve, c.ceiling, c.reserve, c.seats);
                                                    }
                                                    continue;
                                                }
                                                if n == crate::chips::KEYCHECK_WATCH {
                                                    // Phase 8 sp6: the key-check's watch, in its own words
                                                    eprintln!("  [operating] the kernel watches {n} > 0 (a seated body that could not prove who and what it is; the cadence is {} s)", crate::chips::cadence_s());
                                                    continue;
                                                }
                                                eprintln!("  [operating] the kernel watches {n} < {} (unknown turns nothing red)", crate::operating::TARGET);
                                            }
                                        }
                                        Err(e) => eprintln!("the kernel's measurement watches could not be declared: {e}"),
                                    }
                                    break;
                                }
                                Err(e) => {
                                    if attempt == 19 {
                                        eprintln!("the intent rail could not declare at boot: {e}");
                                    }
                                    tokio::time::sleep(Duration::from_millis(300)).await;
                                }
                            }
                        }
                        if let Err(e) = intent_live::turn(&mut g, &w).await {
                            eprintln!("the intent rail's turn stumbled: {e}");
                        }
                        // slice 2: requests at the front desk move on the same beat
                        if let Err(e) = crate::intake_live::turn(&mut g, &w).await {
                            eprintln!("the front desk's turn stumbled: {e}");
                        }
                        // slice 3: plans in the making move on the same beat
                        if let Err(e) = crate::planning_live::turn(&mut g, &w).await {
                            eprintln!("the plan-making turn stumbled: {e}");
                        }
                        // slice 6: what a job lacks is followed on its way to being built, before the hand-out reads it
                        if let Err(e) = crate::gaps_live::turn(&mut g, &w).await {
                            eprintln!("the gap road's turn stumbled: {e}");
                        }
                        // slice 5: the objectives of approved plans are handed out and followed on the same beat
                        if let Err(e) = crate::delivery_live::turn(&mut g, &w).await {
                            eprintln!("the hand-out turn stumbled: {e}");
                        }
                        // slice 7: a job whose work is done is counted and closed, and looked back on once
                        if let Err(e) = crate::closing_live::turn(&mut g, &w).await {
                            eprintln!("the closing turn stumbled: {e}");
                        }
                    }
                    Err(e) => eprintln!("the intent rail could not reach the ground: {e}"),
                }
                sleep_unless_stopped(&stop, Duration::from_secs(3)).await;
            }
        }));
    }
    // the door
    {
        let stop = stop.clone();
        let router = router(app);
        tasks.push(tokio::spawn(async move {
            let shutdown = async move {
                while !stop.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            };
            if let Err(e) = axum::serve(
                listener,
                router.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(shutdown)
            .await
            {
                eprintln!("the door fell: {e}");
            }
        }));
    }
    Ok(Lit {
        port,
        group,
        stop,
        dispatcher_ready,
        feed_ready,
        meter,
        feed,
        bodies: bodies_arc,
        tasks,
        kafka: w.kafka.clone(),
    })
}

/// One keeper's beat (`BridgeRig._keeper_beat` · `_stable_beat`): under the
/// keeper's DID when the keeper is joined here; its words on the kernel's stderr.
async fn keeper_beat(beats: &Arc<Pool>, w: &World, keeper: &str, gw: Option<&Gateway>) {
    let mut g = match beats.borrow().await {
        Ok(g) => g,
        Err(e) => {
            eprintln!("the {keeper}'s beat could not reach the ground: {e}");
            return;
        }
    };
    let did = match services_live::did_of_body(g.client(), &w.scope, keeper).await {
        Ok(Some(d)) => d,
        Ok(None) => return, // the keeper is not seated here (yet)
        Err(e) => {
            eprintln!("the {keeper}'s beat stumbled: {e}");
            return;
        }
    };
    let out = if keeper == "stablekeeper" {
        let ready = match gw {
            Some(g) => g.ready().await,
            None => false,
        };
        stable_live::keeper_beat(&mut g, w, &did, if ready { gw } else { None }).await
    } else {
        crate::mcp_live::keeper_beat(&mut g, w, &did).await
    };
    match out {
        Ok(v) => {
            let bad: Vec<String> = v["checked"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter(|c| c["ok"] == json!(false))
                        .map(|c| python_str(&c["name"]))
                        .collect()
                })
                .unwrap_or_default();
            let proposed: Vec<String> = v["proposed"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|p| format!("{} {}", python_str(&p["kind"]), python_str(&p["name"])))
                        .collect()
                })
                .unwrap_or_default();
            if !bad.is_empty() || !proposed.is_empty() {
                eprintln!(
                    "the {keeper}'s beat: {} checked{}{}",
                    v["checked"].as_array().map(|a| a.len()).unwrap_or(0),
                    if bad.is_empty() {
                        String::new()
                    } else {
                        format!(", UNHEALTHY: {}", bad.join(", "))
                    },
                    if proposed.is_empty() {
                        String::new()
                    } else {
                        format!(", proposed: {}", proposed.join(", "))
                    }
                );
            }
        }
        Err(e) => eprintln!("the {keeper}'s beat stumbled: {e}"),
    }
}

/// A beat's rest, cut short by the stop (so a stop is felt within 100 ms).
async fn sleep_unless_stopped(stop: &AtomicBool, d: Duration) {
    let end = tokio::time::Instant::now() + d;
    while tokio::time::Instant::now() < end && !stop.load(Ordering::Relaxed) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/", get(page))
        .route("/index.html", get(page))
        .route("/feed", get(feed_door))
        .route("/health", get(health))
        .route("/shadow", get(shadow))
        .route("/parked", get(parked_door)) // re-base sp1: the poison events held at
        .route("/parked/advance", post(parked_advance)) // … and the person's word to go past one
        .route("/ask/:id", get(ask_door))
        .route("/facts", get(facts_door)) // W185: the facts a run of notices point at, in one read (?ids=a,b,c — fifty at most)
        .route("/fact/:id", get(fact_door)) // row 4, panel sp2: a fact by its message id — the feed's pointer read through one door
        .route("/ask", post(ask_post))
        .route("/asks", get(asks_door))
        .route("/residents", get(residents_door))
        .route("/crew", get(crew_door))
        .route("/sessions", get(sessions_get).post(sessions_post))
        .route("/session/:id", get(session_door))
        .route("/recall", get(recall_door))
        .route("/export", get(export_door))
        .route("/digest/:id", get(digest_door))
        .route("/digest", post(digest_post))
        .route("/guide", get(guide_door))
        .route("/map", get(map_door))
        .route("/proof", get(proof_door))
        .route("/analyzer", get(analyzer_door))
        .route("/services", get(services_door).post(services_post))
        .route("/intentions", get(intentions_door))
        .route("/levers", get(levers_door)) // P7 sp8 row 3c: THE LEVER CATALOGUE — what the kernel itself can pull
        .route("/markers", get(markers_door))
        .route("/markers/kinds", get(markers_kinds).post(markers_declare)) // re-base sp1: the four Python-only doors cross
        .route("/mark", post(mark_door))
        .route("/mitl", get(mitl_door).post(mitl_toggle))
        .route("/impact", post(impact_door))
        .route("/monitor", get(monitor_door))
        .route("/profile", get(profile_door).post(profile_post)) // P7 sp8: the human's own profile — theirs to see and adjust (W58)
        .route("/world", get(world_door)) // P7 sp7: the world card — the universe, its cell, its epoch, its peers
        .route("/world/rehome", post(world_rehome)) // P7 sp7: re-home the universe — held at L2, the epoch advances on the yes
        .route("/levels", get(levels_door)) // Phase 8 sp1: THE PATH — every level of this universe, what stands here and what rolls up
        .route("/levels/context", get(levels_context)) // the cascade at a path: the law folded root → leaf, content-addressed
        .route("/levels/open", post(levels_open)) // a floor or room opened on a governing seat's word — held at L2
        .route("/drafts", get(drafts_door).post(drafts_post)) // Phase 8 sp2: THE DRAFT SHELF — the seat's own drafts; saving one is routine
        .route("/drafts/discard", post(drafts_post))
        .route("/drafts/cut", post(drafts_post)) // THE CUT — a draft onto the shelf, held at the class's level
        .route("/benches", get(benches_door).post(benches_post)) // Phase 8 sp8 THE BENCH (canon 0011): one effort, one row — the seat's own benches
        .route("/benches/:name", get(benches_door).post(benches_post)) // one bench whole · its step, state and hold kept (routine)
        .route("/benches/:name/close", post(benches_post)) // let the effort go — routine, like discard and decline
        .route("/benches/:name/work", post(benches_post)) // THE STUDIO sp10 ONE WORD TO WORK: one hold for the chain (L2)
        .route("/wear", get(wear_door)) // THE WEAR TABLE — which body wears which component at which version
        .route("/experiments", get(experiments_door)) // Phase 8 sp4: THE EXPERIMENT — this universe's experiments, one whole by id
        .route("/hops", get(hops_door)) // Phase 8 sp9b THE REPLAY (canon 0011 §4b): the hops a compiled graph took — by ask, or by run and case
        .route("/experiments/promote", post(experiments_post)) // the stamped promotion — held at L2 (an agent) · L3 (a resident)
        .route("/experiments/decline", post(experiments_post)) // the human's no — routine, recorded
        .route("/seats", get(seats_door)) // the promoted agents' seats — where each stands and its rung
        .route("/measurements", get(measurements_door)) // Phase 8 sp5: THE OPERATING STATE — the five, measured live
        .route("/keychecks", get(keychecks_door)) // Phase 8 sp6: THE KEY-CHECK — every seated body's proofs, newest first, and the tally
        .route("/includes", get(includes_door)) // the session's crew: the four, and the summoned
        .route("/detections", get(detections_door)) // 0.3.0 A5a THE DETECTIONS BOOK — what the approval rules stopped, for a governing seat
        .route("/detections/seen", post(detections_seen_post))
        .route("/feedback", post(feedback_post).get(feedback_door)) // a thumb on a reply — routine, recorded
        .route("/summon", post(summon_post)) // summon generalized — a summonable body into the session's crew
        .route("/bodies/rest", post(bodies_rung)) // the ladder: rest (L2) · decommission (L3) · restore (L2)
        .route("/bodies/decommission", post(bodies_rung))
        .route("/bodies/restore", post(bodies_rung))
        .route("/seam", post(seam_post)) // P7 sp7: the seam — signed messages between peer cells
        .route("/asks/stop", post(asks_stop)) // P7 sp7: the human stops a routed ask (rule 11) · sp2: or a local one left waiting
        .route("/watches/rest", post(watches_rest)) // the honest glass sp2 (W86): a watch rested — rule 11's lever
        .route("/peers/forget", post(peers_forget)) // the honest glass sp2 (W87): a peer let go — a governing seat's word
        .route("/schedules", post(schedules_post))
        .route("/schedules/rest", post(schedules_rest))
        .route("/schedules/:runner", get(schedules_door))
        .route("/harness", get(harness_door))
        .route("/harness/run", post(harness_run))
        .route("/harness/ab", post(harness_ab))
        .route("/delta", post(delta_post))
        .route("/bodies", get(bodies_door))
        .route("/bodies/restart", post(bodies_restart))
        .route("/minds", get(minds_door).post(minds_post))
        .route("/minds/spend", get(minds_spend))
        .route("/minds/fuel", get(minds_fuel))
        .route("/minds/search", get(minds_search))
        .route("/minds/assign", post(minds_post))
        .route("/minds/unassign", post(minds_post))
        .route("/minds/refill", post(minds_post))
        .route("/minds/check", post(minds_post))
        .route("/minds/retire", post(minds_post))
        .route("/minds/restore", post(minds_post))
        .route("/services/version", post(services_post))
        .route("/services/check", post(services_post))
        .route("/services/retire", post(services_post))
        .route("/services/restore", post(services_post))
        .route("/services/mcp", post(services_post))
        .route("/intentions/stop", post(intentions_stop))
        .route("/intentions/restart", post(intentions_restart))
        .route("/confirm", post(confirm_post))
        .route("/confirm/begin", post(confirm_begin_post)) // 0.3.0 A0b: THE PASSKEY ON THE GROUND
        .route("/devices", get(devices_door))
        .route("/devices/begin", post(devices_begin_post))
        .route("/devices/finish", post(devices_finish_post))
        .route("/devices/remove", post(devices_remove_post))
        .route("/approvals", get(approvals_door))
        .route("/identities", get(identities_door)) // 0.3.0 A1: every self — its birth, the yes behind it, who still awaits one
        .route("/identities/approve", post(identities_approve_post)) // THE ONE YES — the owner's, held for the code
        .route("/identities/probation", post(identities_probation_post)) // 0.3.0 A5b PROBATION: a governing person's word
        .route("/intakes", get(intakes_door)) // slice 2 THE FRONT DESK: my requests still being sized, opened, or waiting on my form
        .route("/plans", get(plans_door)) // slice 3 THE PLAN PAGE: my plans in the making and made (`?intention=` one, whole)
        .route("/plans/tries/stop", post(plans_tries_stop_post)) // evolution, second piece: the owner stops the tries of a job's drafts and reads them as they are
        .route("/plans/better", post(plans_better_post)) // evolution, third piece: the owner asks for a better version from one finished step
        .route("/evolution/parked", get(evolution_parked_door)) // … a person's parked list, and what each item waits for
        .route("/evolution/parked/wake", post(evolution_parked_post)) // … its owner tries a parked item again now,
        .route("/evolution/parked/stop", post(evolution_parked_post)) // … stops it,
        .route("/evolution/parked/park", post(evolution_parked_post)) // … or parks it again
        .route("/services/serves", post(services_serves_post)) // … the owner says a tool server serves documents, or the web
        .route("/plans/again", post(plans_again_post)) // … the owner asks for a plan that could not be written to be written again
        .route("/plans/picture", get(plans_picture_door)) // slice 5 THE LIVE PICTURE: a job's work as it stands, or as it stood (`?intention=` · `?at=`)
        .route("/plans/objective/again", post(plans_objective_again_post)) // … an objective that ended without being done is handed out again
        .route("/plans/check", post(plans_check_post)) // 8c: the owner looks at a line of a check that waits for them
        .route("/plans/accept", post(plans_accept_post)) // … or accepts an objective a check did not see done (held for a deliberate yes)
        .route("/gaps", get(gaps_door)) // slice 6 THE GAP ROAD: what a job lacks and where each stands (`?intention=`), its owner's alone
        .route("/closes", get(closes_door)) // slice 7 CLOSE AND LEARN: my closed jobs, the newest first, and their sum
        .route("/saved", get(saved_door)) // … the plans I kept for next time
        .route("/saved/keep", post(saved_keep_post)) // … the owner keeps a closed job's plan, under a name
        .route("/saved/drop", post(saved_drop_post)) // … or stops a kept plan from being offered
        .route("/saved/back", post(saved_back_post)) // 8b step D: the owner puts a kept plan the kernel set aside back
        .route("/saved/evolve", post(saved_evolve_post)) // … or sends it to be written again
        .route("/gaps/send", post(gaps_send_post)) // … the owner asks for something a job lacks to be built
        .route("/plans/approve", post(plans_approve_post)) // slice 4: the owner's one yes to a plan, held like any of the kernel's own acts
        .route("/plans/refuse", post(plans_refuse_post)) // … or the plan sent back, with words for the planner or with none
        .route("/intakes/answer", post(intakes_answer_post)) // … the person answers IntentOps's form, once
        .route("/intakes/again", post(intakes_again_post)) // IntentOps gave no form (it could not think, or did not answer): the person asks it once more
        .route("/pace", get(pace_door).post(seconds_post)) // 0.3.0 B4: the pace of the built-in agents' checks (the owner changes it, held for the code)
        .route("/council", get(council_door).post(seconds_post)) // 0.3.0 A5d LEVEL 5: the council (the owner names it, held for the code)
        .route("/seconds", get(seconds_door)) // 0.3.0 A5c LEVEL 4: who manages whom, who stands in for whom
        .route("/managers", post(seconds_post)) // the owner records a manager (held for the code)
        .route("/standins", post(seconds_post)) // a person names their own stand-in (held for the code)
        .route("/standins/end", post(seconds_post)) // a person ends their own stand-ins, now
        .route("/devices/remove-other", post(seconds_post)) // another person's lost passkey: the asker's code, then a second person
        .route("/identities/attr", post(identities_attr_post)) // 0.3.0 A2b: the owner marks a self's criticality or classification
        .route("/objectives", get(objectives_door)) // 0.3.0 A3b THE RECORDS: what was wanted here, and whether it happened
        .route("/queries", get(queries_door)) // 0.3.0 A4c THE KEPT LOOKUP: what agents looked up; never the rows
        .route("/query", post(query_post)) // 0.3.0 A4b THE WALK: a lookup over the stored links — read-only, no model
        .route("/associations", post(associations_post)) // 0.3.0 A3b: a person links two things — the link is their yes, stored
        .route("/builtins", get(builtins_door)) // 0.3.0 A2b: what this kernel ships built in — what has the owner's yes, what waits
        .route("/builtins/approve", post(builtins_approve_post)) // FIRST LIGHT — the owner's yes over the waiting items, held for the code
        .route("/legacy/approve", post(legacy_approve_post)) // THE OLD RECORDS — one approval the pre-0.3 intentions hang from
        .route("/enroll", post(enroll_post))
        .route("/enroll/confirm", post(enroll_confirm_post))
        .route("/seat", get(seat_get).post(seat_post)) // P7 sp8 row 3: the seat — the person's code in, the token out
        .route("/seat/leave", post(seat_leave)) // the person ends their own seat — recorded
        .route("/join", get(desk_door).post(join_post)) // P7 sp8 row 3b: THE MACHINE JOIN DESK — a body asks and is challenged; the desk is a seated read
        .route("/join/prove", post(join_prove)) // the body's signature over the desk's own nonce
        .route("/join/lease", post(join_lease)) // the admitted body collects its lease with the same key
        .route("/join/:id", get(join_door)) // a join's status (open: the id is its own secret; the lease never rides it)
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(middleware::from_fn_with_state(app.clone(), gate)) // P7 sp8 row 3: THE GATE at every door
        .layer(middleware::from_fn(clock)) // row 4, panel sp3: THE CLOCK outside the gate — the whole knock is timed
        .with_state(app)
}

/// P7 sp8 row 3: THE GATE at every door — the browser origin closed, the knock ceiling,
/// the seat read from the bearer (the feed: its `seat` query), the door's need against
/// the seat's grants. An open door (the page, the health, the guide, the world checks,
/// the seat door, the enrollment's confirm, the seam, the bodies' display door) passes
/// with a per-address ceiling; `/enroll` stands open while no one holds the ground (the
/// ceremony). The unseated wear one face (401); a seated person lacking the grant wears
/// the proof's (403). Law for law with the Python handler's `_admit`.
async fn gate(
    State(app): State<Arc<App>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    mut req: axum::extract::Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let method = req.method().as_str().to_string();
    let query = req.uri().query().map(str::to_string);
    let (origin, host, authorization) = {
        let header = |name: &str| -> Option<String> {
            req.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        };
        (header("origin"), header("host"), header("authorization"))
    };
    if !seat::origin_ok(origin.as_deref(), host.as_deref()) {
        return answer(403, one_face());
    }
    let needs = seat::door_needs(&method, &path);
    let by_addr = format!("addr:{}", addr.ip());
    if needs == "open" {
        if !app.gate.knock(&by_addr) {
            return answer(429, seat::busy());
        }
        return next.run(req).await;
    }
    let mut tok = seat::bearer(authorization.as_deref());
    if tok.is_none() && path == "/feed" {
        tok = query.as_deref().and_then(|q| {
            q.split('&')
                .find_map(|kv| kv.strip_prefix("seat=").map(str::to_string))
        });
    }
    // the offline half first (no ground for a forged seat); the ceiling spent BEFORE the ground is asked (a
    // flood never reaches it); then the gate's memory, and the ground once per SEEN_S
    let mut seated = None;
    if let Some(off) = tok
        .as_deref()
        .and_then(|t| seat_live::offline(&app.kernel, t))
    {
        if !app.gate.knock(&off.person) {
            return answer(429, seat::busy());
        }
        seated = app.gate.remembered(&off.seat_id);
        if seated.is_none() {
            if let Ok(g) = ground(&app).await {
                seated = seat_live::on_ground(&g, &app.cfg.world, off)
                    .await
                    .unwrap_or(None);
                if let Some(s) = &seated {
                    app.gate.remember(s);
                }
            }
        }
    }
    let Some(s) = seated else {
        if needs == "enroll" {
            let held = match ground(&app).await {
                Ok(g) => seat_live::owner(&g, scope(&app))
                    .await
                    .ok()
                    .flatten()
                    .is_some(),
                Err(_) => true,
            };
            if !held {
                if !app.gate.knock(&by_addr) {
                    return answer(429, seat::busy());
                }
                return next.run(req).await;
            }
        }
        return answer(401, seat::not_seated());
    };
    if needs == "govern" && !s.govern {
        return answer(403, one_face());
    }
    // P7 sp8 row 3b: a body's LEASE opens its own words and nothing more; a person's seat never speaks as a body
    if (needs == "lease") != (s.role == "body") {
        return answer(403, one_face());
    }
    req.extensions_mut().insert(s);
    next.run(req).await
}

/// `GET /seat` — the seat door's face: is this ground held? how long is a seat?
async fn seat_get(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        Ok::<_, RoadError>(
            json!({"ceremony": seat_live::owner(&g, scope(&app)).await?.is_none(),
                                  "hours": seat_live::hours()}),
        )
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

const PERSON_GRAMMAR: &str = "a person is named by a lower-case name (letters, digits, - or _; 2 to 24) or their did:orreth:person:… DID";

/// `POST /seat {person, code}` — the person's code from their authenticator; the token back (201).
async fn seat_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let Some(person) = seat::person_did(p["person"].as_str()) else {
        return answer(400, json!({"error": PERSON_GRAMMAR}));
    };
    let code = s_opt(&p, "code");
    let out = async {
        let mut g = ground(&app).await?;
        seat_live::take(
            &mut g,
            &app.cfg.world,
            &app.kernel,
            &person,
            code.as_deref(),
            None,
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `POST /seat/leave` — the seated person ends their own seat (200).
async fn seat_leave(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let out = async {
        let mut g = ground(&app).await?;
        let made =
            seat_live::leave(&mut g, &app.cfg.world, &seated.seat_id, &seated.person).await?;
        app.gate.forget(&seated.seat_id); // this kernel forgets the seat at once
        Ok::<_, RoadError>(made)
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

type Q = Query<HashMap<String, String>>;

/// The door's JSON answer, with the headers the Python handler sends.
fn answer(code: u16, v: Value) -> Response {
    (
        StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        [(header::CONTENT_TYPE, "application/json")], // P7 sp8 row 3: no open origin — the glass is served by this door
        v.to_string(),
    )
        .into_response()
}

/// Every refusal at a door, by its face: the one face (403), kernel-required
/// (403, in words), a refusal in words (400), a door not yet served (501), a
/// rail's fall (500). A proof's demand never reaches here — the door holds.
fn refuse(e: RoadError) -> Response {
    match e {
        RoadError::NotConfirmed { .. } => answer(403, one_face()),
        RoadError::NotSeated => answer(401, seat::not_seated()),
        RoadError::Busy => answer(429, seat::busy()),
        RoadError::Forbidden(w) => answer(403, json!({"error": w})),
        RoadError::Refused(w) => answer(400, json!({"error": w})),
        RoadError::NotYet(w) => answer(501, json!({"error": w})),
        RoadError::Rail(r) => answer(500, json!({"error": r.to_string()})),
        RoadError::ProofRequired { level, what, .. } => {
            answer(400, json!({"error": format!("{what} needs {level}")}))
        }
    }
}

/// Row 4, panel sp3: a door stands on a LINE borrowed from the pool — back in the
/// pool when the knock is answered, never a fresh connection per knock.
async fn ground(app: &App) -> Result<Line, RoadError> {
    app.pool.borrow().await
}

/// Row 4, panel sp3: THE CLOCK at every door — how long the knock took, from the
/// gate to the answer, one sample under the door's name (`doors::door_name`); the
/// Monitoring folds it to a p50 and a p95 per door and the judge watches it.
async fn clock(req: axum::extract::Request, next: Next) -> Response {
    let method = req.method().as_str().to_string();
    let path = req.uri().path().to_string();
    let t0 = std::time::Instant::now();
    let res = next.run(req).await;
    if path != "/feed" {
        // the feed is a stream, not a knock: its life is not a door's latency
        crate::doors::record(&method, &path, t0.elapsed().as_secs_f64() * 1000.0);
    }
    res
}

fn scope(app: &App) -> &str {
    &app.cfg.world.scope
}

/// `str(p.get(k) or default)` — Python's door idiom.
fn s_or<'a>(p: &'a Value, k: &str, default: &'a str) -> String {
    let v = &p[k];
    if crate::py::truthy(v) {
        python_str(v)
    } else {
        default.to_string()
    }
}

/// `str(p.get(k) or "") or None`.
fn s_opt(p: &Value, k: &str) -> Option<String> {
    let v = s_or(p, k, "");
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

fn body_json(body: &Bytes) -> Value {
    if body.is_empty() {
        return json!({});
    }
    serde_json::from_slice(body).unwrap_or(json!({}))
}

async fn page(State(app): State<Arc<App>>) -> Response {
    match std::fs::read(&app.cfg.glass) {
        Ok(html) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")],   // JB 2026-12-31: a browser never keeps an old copy of the Console
            html,
        )
            .into_response(),
        Err(e) => answer(
            500,
            json!({"error": format!("the glass is not at {} — {e}", app.cfg.glass.display())}),
        ),
    }
}

fn frame(n: &Value) -> Event {
    if n["delta"] == json!(true) {
        // P7 sp6: a body's words as they form — `event: delta`, no revision (as the Python feed frames it)
        return Event::default().event("delta").data(n.to_string());
    }
    Event::default()
        .id(n["rev"].as_u64().unwrap_or(0).to_string())
        .data(n.to_string())
}

async fn feed_door(State(app): State<Arc<App>>, headers: HeaderMap) -> Response {
    let rx = app.feed.subscribe();
    let last = headers
        .get("last-event-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok());
    let missed: Vec<Event> = match last {
        None => Vec::new(),
        Some(rev) => match app.feed.since(rev) {
            None => vec![Event::default().event("resync").data(
                r#"{"reason": "the gap outlived the ring - fetch a fresh snapshot through the doors"}"#,
            )],
            Some(ns) => ns.iter().map(frame).collect(),
        },
    };
    let live = BroadcastStream::new(rx)
        .filter_map(|r| r.ok())
        .map(|n| frame(&n));
    let stream = tokio_stream::iter(missed)
        .chain(live)
        .map(Ok::<_, Infallible>);
    Sse::new(stream)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keepalive"),
        )
        .into_response()
}

async fn health(State(app): State<Arc<App>>) -> Response {
    answer(
        200,
        // JB's ask 2026-09-28: a LIVE version number up top — the kernel says what it is (its crate
        // version, which kernel, when it was lit); the glass reads it here, never from its own words
        // re-base sp1 (lock 2): and which schema the ground holds against this kernel's own
        json!({"rev": app.feed.rev(), "clients": app.feed.clients(),
               "version": env!("CARGO_PKG_VERSION"), "kernel": "rust", "lit_at": app.lit_at,
               "schema": app.schema.to_value()}),
    )
}

/// re-base sp1: THE PARKED — every poison event the dispatcher holds at, with its
/// evidence, newest first (both kernels).
async fn parked_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let rows = crate::inbox::parked(&g, None, 50).await?;
        Ok::<_, RoadError>(json!({"parked": rows, "consumer": dispatcher::CONSUMER,
                                  "held": rows.iter().filter(|r| r["consumer"] == json!(dispatcher::CONSUMER)).count()}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// re-base sp1: the operator's explicit decision (a governing seat) — advance the
/// dispatcher past a parked poison; the advance is a recorded fact in the person's name.
async fn parked_advance(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let Some(id) = p["parked_id"].as_i64() else {
        return answer(
            400,
            json!({"error": "name the parked event: {parked_id} (GET /parked lists them)"}),
        );
    };
    let out = async {
        let mut g = ground(&app).await?;
        let sc = scope(&app).to_string();
        Ok::<_, RoadError>(crate::inbox::advance(&mut g, &sc, id, &seated.person).await?)
    }
    .await;
    match out {
        Ok(Some(v)) => answer(202, v),
        Ok(None) => answer(404, json!({"error": "no such parked event"})),
        Err(e) => refuse(e),
    }
}

/// Rust-only: the dispatcher's meter — what this life dispatched, absorbed, skipped.
async fn shadow(State(app): State<Arc<App>>) -> Response {
    let (d, a, s) = app.meter.read();
    answer(
        200,
        json!({
            "port": app.port, "scope": scope(&app), "ns": app.cfg.world.ns,
            "group": app.group, "consumer": dispatcher::CONSUMER,
            "dispatched": d, "absorbed": a, "skipped": s,
            "human_zone": app.cfg.human_zone, "glass": app.cfg.glass.display().to_string(),
        }),
    )
}

/// Row 4, panel sp2: THE FACT DOOR — a committed fact by its message id, the pointer
/// every feed notice carries. The glass reads what a notice points at through this one
/// door instead of a door per topic. Only this world's facts; anything else is "no such
/// fact" — one face (rule 4). A seated read, like `/ask/<id>`.
async fn fact_door(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        Ok::<_, RoadError>(outbox::fact_by_id(&g, &id).await?)
    }
    .await;
    match out {
        Ok(Some(e)) if e["universe_id"].as_str() == Some(scope(&app)) => answer(
            200,
            json!({
                "message_id": e["message_id"], "type": e["type"], "occurred_at": e["occurred_at"],
                "payload": e["payload"], "authority_chain": e["authority_chain"],
                "correlation_id": e["correlation_id"], "marker": e["marker"],
            }),
        ),
        Ok(_) => answer(404, json!({"error": "no such fact"})),
        Err(e) => refuse(e),
    }
}

/// W185 (2026-12-22): `GET /facts?ids=a,b,c` — the facts a run of notices point at, in
/// ONE read (fifty at most). Only this world's facts; an id that is not here, or is
/// another world's, is simply absent (rule 4: one face).
const FACTS_MAX: usize = 50;

async fn facts_door(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    let mut named: Vec<String> = Vec::new();
    for id in q.get("ids").map(String::as_str).unwrap_or("").split(',') {
        if !id.is_empty() && !named.iter().any(|x| x == id) {
            named.push(id.to_string());
        }
    }
    if named.len() > FACTS_MAX {
        return answer(400, json!({"error": format!("one read names at most {FACTS_MAX} facts")}));
    }
    let out = async {
        let g = ground(&app).await?;
        Ok::<_, RoadError>(outbox::facts_by_ids(&g, &named).await?)
    }
    .await;
    match out {
        Ok(found) => {
            let mut facts = serde_json::Map::new();
            for e in found {
                if e["universe_id"].as_str() != Some(scope(&app)) {
                    continue;
                }
                if let Some(id) = e["message_id"].as_str() {
                    facts.insert(
                        id.to_string(),
                        json!({
                            "message_id": e["message_id"], "type": e["type"], "occurred_at": e["occurred_at"],
                            "payload": e["payload"], "authority_chain": e["authority_chain"],
                            "correlation_id": e["correlation_id"], "marker": e["marker"],
                        }),
                    );
                }
            }
            answer(200, json!({"facts": facts}))
        }
        Err(e) => refuse(e),
    }
}

async fn ask_door(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        asks::ask_view(&g, scope(&app), &id).await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(200, v),
        Ok(None) => answer(404, json!({"error": "no such ask"})),
        Err(e) => refuse(e),
    }
}

async fn asks_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        asks::asks_view(&g, scope(&app), 30).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"asks": v})),
        Err(e) => refuse(e),
    }
}

async fn residents_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        sessions::residents_view(&g, scope(&app)).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"residents": v})),
        Err(e) => refuse(e),
    }
}

async fn crew_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        sessions::crew_view(&g, scope(&app), Some(&app.templates)).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"crew": v})),
        Err(e) => refuse(e),
    }
}

async fn sessions_get(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    uri: axum::http::Uri,
) -> Response {
    let person = seated.person.clone();
    let away = uri.query().unwrap_or_default().split('&').any(|q| q == "away=1"); // the sessions the person put away
    let out = async {
        let mut g = ground(&app).await?;
        let v = sessions::sessions_view(&mut g, scope(&app), &person, 30, &app.cfg.human_zone, away).await?;
        Ok::<_, RoadError>((v, sessions::sessions_count(&g, scope(&app), &person).await?))
    }
    .await;
    match out {
        Ok((v, counts)) => answer(200, json!({"sessions": v, "counts": counts})),
        Err(e) => refuse(e),
    }
}

async fn sessions_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let person = seated.person.clone();
    let title = s_opt(&p, "title");
    let opt_out = crate::py::truthy(&p["opt_out"]);
    let archive = s_opt(&p, "archive");
    let (one, all_but, back) = (s_opt(&p, "put_away").or(s_opt(&p, "bring_back")), s_opt(&p, "put_away_all_but"), s_opt(&p, "bring_back").is_some());
    if one.is_some() || all_but.is_some() {
        // JB 2027-01-01: put a session away, or bring it back; nothing is erased
        let out = async {
            let g = ground(&app).await?;
            sessions::put_away(&g, scope(&app), &person, one.as_deref(), all_but.as_deref(), back).await
        }
        .await;
        return match out {
            Ok(v) => answer(200, v),
            Err(RoadError::Refused(why)) => answer(if why == sessions::NO_SESSION { 404 } else { 409 }, json!({"error": why})),
            Err(e) => refuse(e),
        };
    }
    let out = async {
        let mut g = ground(&app).await?;
        sessions::open_session(
            &mut g,
            scope(&app),
            &person,
            title.as_deref(),
            opt_out,
            archive.as_deref(),
            &app.cfg.human_zone,
        )
        .await
    }
    .await;
    match out {
        Ok(sid) => answer(201, json!({"session_id": sid})),
        Err(e) => refuse(e),
    }
}

/// P7 sp5: verbatim recall (MEM-1) — by ref (as of a time, or its lineage), by ask, by session, by window.
async fn recall_door(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    Query(q): Q,
) -> Response {
    let person = seated.person.clone();
    let window = match (q.get("from"), q.get("to")) {
        (Some(f), Some(t)) if !f.is_empty() && !t.is_empty() => Some((f.as_str(), t.as_str())),
        _ => None,
    };
    let opt = |k: &str| q.get(k).map(String::as_str).filter(|v| !v.is_empty());
    let out = async {
        let g = ground(&app).await?;
        crate::store::recall_view(
            &g,
            scope(&app),
            opt("ref"),
            opt("ask"),
            opt("session"),
            window,
            &person,
            opt("at"),
            q.get("history").map(String::as_str) == Some("1"),
        )
        .await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(200, v),
        Ok(None) => answer(404, json!({"error": "nothing recalled — one face"})),
        Err(RoadError::Rail(r))
            if r.to_string().contains("timestamp")
                || r.to_string().contains("invalid input syntax") =>
        {
            answer(
                400,
                json!({"error": "the window is two ISO times, from and to"}),
            )
        }
        Err(e) => refuse(e),
    }
}

/// P7 sp5: the compliance export — a READ, the requester's own asks only, SIGNED by the kernel's self.
async fn export_door(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    Query(q): Q,
) -> Response {
    let person = seated.person.clone();
    let fmt = q
        .get("format")
        .cloned()
        .filter(|f| !f.is_empty())
        .unwrap_or_else(|| "json".into());
    if fmt != "json" && fmt != "csv" {
        return answer(400, json!({"error": "format is json or csv"}));
    }
    let window = match (q.get("from"), q.get("to")) {
        (Some(f), Some(t)) if !f.is_empty() && !t.is_empty() => Some((f.as_str(), t.as_str())),
        _ => None,
    };
    let opt = |k: &str| q.get(k).map(String::as_str).filter(|v| !v.is_empty());
    let out = async {
        let g = ground(&app).await?;
        crate::export_live::build(
            &g,
            scope(&app),
            &person,
            opt("session"),
            window,
            opt("marker"),
            Some(&app.kernel),
        )
        .await
    }
    .await;
    match out {
        Ok(bundle) if fmt == "csv" => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"orreth-compliance.csv\"",
                ),
            ],
            crate::export::to_csv(&bundle),
        )
            .into_response(),
        Ok(bundle) => answer(200, bundle),
        Err(RoadError::Rail(r))
            if r.to_string().contains("timestamp")
                || r.to_string().contains("invalid input syntax") =>
        {
            answer(
                400,
                json!({"error": "the window is two ISO times, from and to"}),
            )
        }
        Err(e) => refuse(e),
    }
}

/// THE GUIDE (JB's seed, walk #13): kept by the kernel beside the glass — the same words on every door.
async fn guide_door(State(app): State<Arc<App>>) -> Response {
    let path = app
        .cfg
        .glass
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("guide").join("guide.v0.json"));
    let read = path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    match read {
        Some(v) => answer(200, v),
        None => answer(
            500,
            json!({"error": format!("the guide is not at {}", path.map(|p| p.display().to_string()).unwrap_or_default())}),
        ),
    }
}

/// HOW THE KERNEL WORKS (canon 0011 §4c, JB 2026-10-14: "Orreth as a kernel needs one of these
/// that we can manage and adjust as kernel does"): the kernel's own map — a DECLARATION kept beside
/// the guide and served the same on every door, in the one graph model (a node may contain a graph;
/// a top-level edge names a node by its path, region:part). This kernel adds its LIVE numbers —
/// which kernel, its version and schema, how many doors it answers, how many topics the feed
/// carries, how many tables the ground holds — so the drawing is lit by the kernel it is drawn on,
/// never a static picture. Law for law with the Python reference's `map_view`.
async fn map_door(State(app): State<Arc<App>>) -> Response {
    let path = app
        .cfg
        .glass
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("guide").join("kernel-map.v0.json"));
    let read = path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    match read {
        Some(mut v) => {
            v["live"] = json!({
                "kernel": "rust", "version": env!("CARGO_PKG_VERSION"), "schema": crate::schema::SCHEMA_VERSION,
                "doors": crate::doors::KNOWN.len(), "topics": crate::asks::FEED_TOPICS.len(),
                "tables": crate::schema::tables().len(),
            });
            answer(200, v)
        }
        None => answer(
            500,
            json!({"error": format!("the map is not at {}", path.map(|p| p.display().to_string()).unwrap_or_default())}),
        ),
    }
}

/// P7 sp5: the short version, and every source it cites.
async fn digest_door(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::digest::of_session(&g, scope(&app), &id).await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(200, v),
        Ok(None) => answer(404, json!({"error": "no digest yet — one face"})),
        Err(e) => refuse(e),
    }
}

/// P7 sp5: on demand, or rebuild.
async fn digest_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let sid = s_or(&p, "session", "");
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        crate::digest::build(&mut g, scope(&app), &sid, &person, &app.cfg.human_zone).await
    }
    .await;
    match out {
        Ok(Some(v)) => {
            let code = if v["new"].as_bool().unwrap_or(false) {
                201
            } else {
                200
            };
            answer(code, v)
        }
        Ok(None) => answer(404, json!({"error": "no such session"})),
        Err(e) => refuse(e),
    }
}

async fn session_door(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        sessions::session_view(&g, scope(&app), &id).await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(200, v),
        Ok(None) => answer(404, json!({"error": "no such session"})),
        Err(e) => refuse(e),
    }
}

async fn proof_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        let waiting = crate::firstlight_live::awaiting_count(&mut g, &app.cfg.world, &app.cfg.spine).await?; // 0.3.0 A2b: built-in items still waiting for the owner's yes
        let enrolled = proof_live::enrolled(&g, scope(&app), &person).await?;
        let masters = proof_live::masters(&g, scope(&app)).await?;
        let owner = seat_live::owner(&g, scope(&app)).await?;
        let devices = crate::approvals_live::devices(&g, scope(&app), &person, false).await?.len(); // 0.3.0 A0b: how many passkeys stand
        Ok::<_, RoadError>(json!({"person": person, "enrolled": enrolled, "masters": masters, "owner": owner,
                                  "devices": devices, "rp_id": crate::approvals_live::rp(),
                                  "origin_law": crate::origin_live::mode(), // 0.3.0 A2: THE ORIGIN LAW — enforce, or only watching
                                  "builtins_awaiting": waiting,
                                  "seat": {"seat_id": seated.seat_id, "role": seated.role, "expiry": seated.expiry}}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

async fn analyzer_door(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    let out = async {
        let g = ground(&app).await?;
        match q.get("origin").filter(|o| !o.is_empty()) {
            Some(root) => markers_live::origin(&g, scope(&app), root).await,
            None => Ok(json!({"origins": markers_live::origins(&g, scope(&app), 60).await?})),
        }
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

async fn services_door(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    let kind = q.get("kind").cloned().filter(|k| !k.is_empty());
    if let Some(k) = &kind {
        if !SERVICE_KINDS.contains(&k.as_str()) {
            return answer(
                400,
                json!({"error": format!("a kind is one of {}", SERVICE_KINDS.join(", "))}),
            );
        }
    }
    let out = async {
        let g = ground(&app).await?;
        sessions::services_door(&g, scope(&app), kind.as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// P7 sp8 row 3c: the lever catalogue as data — every governed act this kernel can pull, and which it serves.
async fn levers_door() -> Response {
    match crate::levers_live::catalogue() {
        Ok(cat) => answer(
            200,
            json!({"door": crate::levers::DOOR,
                   "levers": cat.iter().map(crate::levers::manifest).collect::<Vec<_>>(),
                   "served": cat.iter().filter(|d| d["doors"].as_array().is_some_and(|a| a.iter().any(|x| x == crate::levers::DOOR)))
                                .filter_map(|d| d["name"].as_str()).collect::<Vec<_>>()}),
        ),
        Err(e) => refuse(e),
    }
}

async fn intentions_door(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    let out = async {
        let g = ground(&app).await?;
        intent_live::listing(
            &g,
            scope(&app),
            q.get("serves").map(String::as_str),
            q.get("kind").map(String::as_str),
            60,
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"intentions": v})),
        Err(e) => refuse(e),
    }
}

async fn markers_door(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        if let Some(root) = q.get("root").filter(|r| !r.is_empty()) {
            let t =
                markers_live::with_words(&g, markers_live::tree(&g, sc, root, 500).await?).await?;
            return Ok(json!({"root": root, "tree": t}));
        }
        if let Some(from) = q.get("from").filter(|r| !r.is_empty()) {
            let a =
                markers_live::with_words(&g, markers_live::ancestry(&g, sc, from).await?).await?;
            return Ok(json!({"from": from, "ancestry": a}));
        }
        let m = markers_live::stream(
            &g,
            sc,
            q.get("kind").map(String::as_str),
            q.get("group").map(String::as_str),
            60,
        )
        .await?;
        Ok::<_, RoadError>(json!({"markers": m}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

// ---- re-base sp1: the four Python-only doors cross — `POST /markers/kinds` · `POST /mark` ·
// `GET/POST /mitl` · `POST /impact` (the reference's `glass.py` mounts, law for law) ----

/// `POST /markers/kinds`: declare a kind — `{kind, group, description}`; the seat's person declares.
async fn markers_declare(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let out = async {
        let g = ground(&app).await?;
        markers_live::declare(
            &g,
            scope(&app),
            &s_or(&p, "kind", ""),
            &s_or(&p, "group", ""),
            &s_or(&p, "description", ""),
            &seated.person,
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `POST /mark`: a human marks from the chat — `{kind, note?, ref?, session?}`; no ref
/// but a session marks the session's latest ask; the marked ask's marker is the parent;
/// every interested body (and intention) is asked to act.
async fn mark_door(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        let mut r#ref = s_or(&p, "ref", "");
        if r#ref.is_empty() && truthy(&p["session"]) {
            let session = python_str(&p["session"]);
            r#ref = g
                .client()
                .query_opt(
                    "SELECT ask_id FROM spine_asks WHERE session = $1 ORDER BY asked_at DESC LIMIT 1",
                    &[&session],
                )
                .await?
                .map(|r| r.get::<_, String>(0))
                .unwrap_or_default();
        }
        if r#ref.is_empty() {
            return Err(RoadError::Refused("nothing to mark yet in this session — a mark lands on the LAST reply here; ask something first, then mark it".into()));
        }
        let parent: Option<String> = g
            .client()
            .query_opt("SELECT marker FROM spine_asks WHERE ask_id = $1", &[&r#ref])
            .await?
            .and_then(|r| r.get(0));
        let note = s_opt(&p, "note");
        let m = markers_live::set_marker(
            &mut g,
            &app.cfg.world,
            &s_or(&p, "kind", ""),
            &r#ref,
            &seated.person,
            parent.as_deref(),
            note.as_deref(),
            None,
        )
        .await?;
        let asked = markers_live::dispatch_interests(&mut g, &app.cfg.world, &m, &r#ref, m["note"].as_str()).await?;
        Ok::<_, RoadError>(json!({"marker": m, "asked": asked}))
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `GET /mitl`: is MITL in the lit crew (for this session, or this person)? what does it
/// wear? every citation (W15).
async fn mitl_door(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    Query(q): Q,
) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::mitl_live::card(
            &g,
            scope(&app),
            q.get("session")
                .map(String::as_str)
                .filter(|s| !s.is_empty()),
            &seated.person,
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /mitl`: the soft toggle — `{summon: bool (default true), session?}`, a recorded fact.
async fn mitl_toggle(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let on = match p.get("summon") {
        None => true,
        Some(v) => truthy(v),
    };
    let out = async {
        let mut g = ground(&app).await?;
        crate::mitl_live::summon(
            &mut g,
            &app.cfg.world,
            &seated.person,
            s_opt(&p, "session").as_deref(),
            on,
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `POST /impact`: "expected impact of this change?" — `{change: {kind, ref or draft, words}, session?}`.
async fn impact_door(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let change = &p["change"];
    if !change.is_object() {
        return answer(
            400,
            json!({"error": "a change is {kind, ref or draft, words}"}),
        );
    }
    let out = async {
        let mut g = ground(&app).await?;
        crate::mitl_live::impact(
            &mut g,
            &app.cfg.world,
            change,
            &seated.person,
            s_opt(&p, "session").as_deref(),
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

async fn markers_kinds(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        markers_live::kinds(&g, scope(&app)).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"kinds": v})),
        Err(e) => refuse(e),
    }
}

/// `POST /ask` — the glass's write, law for law with the Python door: the
/// words validated, the kind read (P23: a typed prefix wins, then the chip's
/// word, then the words' own read), an intention DECLARED, a name at the
/// head selecting its body (W7), then `submit_ask`.
async fn ask_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let text = s_or(&p, "text", "").trim().to_string();
    if text.is_empty() {
        return answer(400, json!({"error": "an empty ask asks nothing"}));
    }
    let person = seated.person.clone();
    let to: Option<Vec<String>> = if crate::py::truthy(&p["to"]) {
        match p["to"].as_array() {
            Some(a) if !a.is_empty() && a.iter().all(Value::is_string) => Some(
                a.iter()
                    .map(|t| t.as_str().unwrap_or_default().to_string())
                    .collect(),
            ),
            _ => {
                return answer(
                    400,
                    json!({"error": "'to' names residents as a list of names"}),
                )
            }
        }
    } else {
        None
    };
    let window: Option<(String, String)> = if crate::py::truthy(&p["window"]) {
        let w = &p["window"];
        if w.is_object() && crate::py::truthy(&w["from"]) && crate::py::truthy(&w["to"]) {
            Some((python_str(&w["from"]), python_str(&w["to"])))
        } else {
            return answer(400, json!({"error": "'window' is {from, to} in ISO time"}));
        }
    } else {
        None
    };
    let session = s_opt(&p, "session");
    let zone = s_opt(&p, "zone");
    let rw = read_words(&text);
    let kind = if rw.pinned {
        rw.kind.clone()
    } else {
        let chip = s_or(&p, "kind", "");
        if chip.is_empty() {
            rw.kind.clone()
        } else {
            chip
        }
    };
    if !ASK_KINDS.contains(&kind.as_str()) {
        return answer(
            400,
            json!({"error": "'kind' is thought, objective, or intention"}),
        );
    }
    let text = if rw.pinned { rw.words.clone() } else { text };
    let pinned = rw.pinned;
    let parent = s_opt(&p, "parent");
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        if kind == "intention" {
            let r2 = read_words(&format!("intention: {text}"));
            let interests = if crate::py::truthy(&p["interests"]) {
                p["interests"]
                    .as_array()
                    .map(|a| a.iter().map(python_str).collect())
                    .unwrap_or_default()
            } else {
                r2.interests.clone().unwrap_or_default()
            };
            let every_s = if crate::py::truthy(&p["every_s"]) {
                p["every_s"]
                    .as_i64()
                    .or_else(|| p["every_s"].as_f64().map(|f| f as i64))
            } else {
                r2.every_s
            };
            let serves = if crate::py::truthy(&p["serves"]) {
                python_str(&p["serves"])
            } else {
                r2.serves.clone().unwrap_or_else(|| "business".into())
            };
            let made = intent_live::declare(
                &mut g,
                w,
                Declare {
                    words: text.clone(),
                    serves,
                    kind: "human".into(),
                    by: person.clone(),
                    interests,
                    planner: "planner".into(),
                    runner: to.as_ref().and_then(|t| t.first().cloned()),
                    every_s,
                    gates: None,
                    watches: p["watches"].as_array().map(|a| a.iter().map(python_str).collect()),   // Phase 8 sp5
                    ..Default::default()
                },
            )
            .await?;
            return Ok((201, json!({"intention": made})));
        }
        // P7 sp7: the fence at the action boundary — a re-homed universe is not this kernel's to serve
        if let Some(words) = crate::cells_live::fence(&g, &w.scope, &app.cell).await? {
            return Err(RoadError::Forbidden(words));
        }
        // P7 sp7: an ask that names a CELL routes home over the seam
        if let Some((cell, name)) = crate::cells::address_home(&text) {
            let id = app
                .seam
                .route_ask(
                    &mut g,
                    w,
                    &cell,
                    &name,
                    &Submit {
                        text: text.clone(),
                        person: person.clone(),
                        to: None,
                        window: window.clone(),
                        session: session.clone(),
                        parent_marker: parent.clone(),
                        kind: Some(kind.clone()),
                        zone: zone.clone(),
                        ..Default::default()
                    },
                )
                .await?;
            return Ok((201, json!({"id": id})));
        }
        // slice 2: THE FRONT DESK — a request to nobody in particular is sized before anyone answers it
        if to.as_ref().is_some_and(|t| t.iter().any(|n| n.eq_ignore_ascii_case(crate::intake::RUNNER))) {
            return Err(crate::world::refused(crate::intake::NO_CHAT));
        }
        if crate::intake::fronted(to.as_deref(), pinned, std::env::var(crate::intake::DIAL).ok().as_deref()) {
            let asked = crate::intake_live::Asked {
                words: text.clone(),
                person: person.clone(),
                to: to.clone(),
                window: window.clone(),
                session: session.clone(),
                kind: Some(kind.clone()),
                parent: parent.clone(),
                zone: zone.clone(),
            };
            if let Some(made) = crate::intake_live::front(&mut g, w, asked).await? {
                return Ok((201, json!({"intake": made})));
            }
        }
        let to = asks::address_to(&g, &w.scope, &text, to).await?;
        let out = asks::submit_ask(
            &mut g,
            w,
            Submit {
                text,
                person,
                to,
                window,
                session,
                parent_marker: parent,
                kind: Some(kind),
                zone,
                ..Default::default()
            },
        )
        .await?;
        Ok::<_, RoadError>((201, out.to_value()))
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

async fn confirm_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let ask_id = s_or(&p, "ask_id", "");
    let approve = crate::py::truthy(&p["approve"]);
    let by = seated.person.clone(); // P7 sp8 row 3: the word is the SEAT's — a master confirms from their own seat
    let code = s_opt(&p, "code");
    let given = p.get("passkey").filter(|v| v.is_object()).cloned(); // 0.3.0 A0b: a device's signature
    let out = async {
        let mut g = ground(&app).await?;
        asks::confirm_ask(
            &mut g,
            &app.cfg.world,
            &ask_id,
            approve,
            &by,
            code.as_deref(),
            given.as_ref(),
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// `POST /confirm/begin {ask_id}` — 0.3.0 A0b: a yes by a device; the statement to sign.
async fn confirm_begin_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let ask_id = s_or(&p, "ask_id", "");
    let out = async {
        let mut g = ground(&app).await?;
        asks::confirm_begin(&mut g, &app.cfg.world, &ask_id, &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `GET /devices` — 0.3.0 A0b: this person's own devices (never the keys).
async fn devices_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let devices = crate::approvals_live::devices(&g, scope(&app), &seated.person, true).await?;
        Ok::<_, RoadError>(json!({"person": seated.person, "rp_id": crate::approvals_live::rp(), "devices": devices}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `GET /identities` — 0.3.0 A1: every self on this ground — its birth, the yes behind it, and who still awaits one.
async fn identities_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let mut g = ground(&app).await?;
        let mut seen = crate::identities_live::listing(&mut g, &app.cfg.world).await?;
        seen["owner"] = json!(seat_live::owner(&g, scope(&app)).await?);
        Ok::<_, RoadError>(seen)
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /identities/approve` — 0.3.0 A1, THE ONE YES: the owner approves the awaiting births, held for the code.
async fn identities_approve_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::identities_live::hold_approve(&mut g, &app.cfg.world, &seated.person, s_opt(&p, "session").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// `POST /identities/attr` — 0.3.0 A2b: the owner marks a self's criticality or classification (closed lists).
async fn identities_attr_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::identities_live::set_attr(&mut g, &app.cfg.world, &s_or(&p, "who", ""), &s_or(&p, "key", ""), &s_or(&p, "value", ""), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `GET /objectives` — 0.3.0 A3b THE RECORDS: what was wanted here and whether it happened (`?id=` one · `?intention=` · `?state=`).
async fn objectives_door(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        if let Some(id) = q.get("id").filter(|s| !s.is_empty()) {
            return Ok::<_, RoadError>(crate::objectives_live::view(g.client(), scope(&app), id).await?.map(|v| (200, v)).unwrap_or((404, json!({"error": "no such objective"}))));
        }
        let limit = q.get("limit").and_then(|n| n.parse::<i64>().ok()).unwrap_or(20);
        let seen = crate::objectives_live::listing(Some(g.key()), g.client(), scope(&app), q.get("intention").map(String::as_str), q.get("state").map(String::as_str), limit).await?;
        Ok((200, seen))
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// `GET /queries` — 0.3.0 A4c THE KEPT LOOKUP: what agents looked up (`?by=` · `?intention=` · `?limit=`).
async fn queries_door(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let limit = q.get("limit").and_then(|n| n.parse::<i64>().ok()).unwrap_or(20);
        crate::objectives_live::lookups(g.client(), scope(&app), q.get("by").map(String::as_str), q.get("intention").map(String::as_str), limit).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /query` — 0.3.0 A4b THE WALK: a lookup — read-only, compiled, cut to this universe.
async fn query_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let g = ground(&app).await?;
        let again = s_or(&p, "again", "");
        if !again.is_empty() {
            return crate::objectives_live::lookup_again(Some(g.key()), g.client(), scope(&app), &again).await; // A4c: a kept lookup, run again from its plan
        }
        crate::objectives_live::lookup_on(Some(g.key()), g.client(), scope(&app), &s_or(&p, "query", ""), None).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /associations` — 0.3.0 A3b THE RECORDS: a person links two things; the link is their yes, stored with it.
async fn associations_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::objectives_live::link(&mut g, &app.cfg.world, &seated.person, &s_or(&p, "from_kind", ""), &s_or(&p, "from_id", ""),
                                     &s_or(&p, "to_kind", ""), &s_or(&p, "to_id", ""), &s_or(&p, "relation", ""), p["found"].as_str()).await // A4d: how it was found
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `GET /builtins` — 0.3.0 A2b: what this kernel ships built in, what has the owner's yes, and what waits.
async fn builtins_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let mut g = ground(&app).await?;
        let mut seen = crate::firstlight_live::listing(&mut g, &app.cfg.world, &app.cfg.spine).await?;
        seen["owner"] = json!(seat_live::owner(&g, scope(&app)).await?);
        Ok::<_, RoadError>(seen)
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /builtins/approve` — 0.3.0 A2b, FIRST LIGHT: the owner approves the waiting built-in items, held for the code.
async fn builtins_approve_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::firstlight_live::hold_approve(&mut g, &app.cfg.world, &app.cfg.spine, &seated.person, s_opt(&p, "session").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// `POST /legacy/approve` — 0.3.0 A2b, THE OLD RECORDS: one approval the pre-0.3 intentions hang from, held for the code.
async fn legacy_approve_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::firstlight_live::hold_legacy(&mut g, &app.cfg.world, &seated.person, s_opt(&p, "session").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// `GET /approvals?ref=` — every yes stored for one thing, each re-checked.
async fn approvals_door(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let r#ref = q.get("ref").cloned().unwrap_or_default();
    let out = async {
        let g = ground(&app).await?;
        let mut seen = Vec::new();
        for a in crate::approvals_live::of_ref(&g, scope(&app), &r#ref).await? {
            seen.push(crate::approvals_live::view(&g, scope(&app), &a).await?);
        }
        Ok::<_, RoadError>(json!({"ref": r#ref, "approvals": seen}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /devices/begin {label, code}` — a device added on the person's code: what the page hands the device.
async fn devices_begin_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let code = s_opt(&p, "code");
    let out = async {
        let mut g = ground(&app).await?;
        crate::approvals_live::device_begin(&mut g, &app.cfg.world, &seated.person, &p["label"], code.as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /devices/finish {challenge_id, client_data_json, attestation_object}` — the device's registration, checked.
async fn devices_finish_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::approvals_live::device_finish(
            &mut g,
            &app.cfg.world,
            &seated.person,
            p["challenge_id"].as_str().unwrap_or_default(),
            p["client_data_json"].as_str().unwrap_or_default(),
            p["attestation_object"].as_str().unwrap_or_default(),
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `POST /devices/remove {device_id, code}` — a person removes one of their own devices, on their code.
async fn devices_remove_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let code = s_opt(&p, "code");
    let out = async {
        let mut g = ground(&app).await?;
        crate::approvals_live::device_remove(
            &mut g,
            &app.cfg.world,
            &seated.person,
            p["device_id"].as_str().unwrap_or_default(),
            code.as_deref(),
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

async fn enroll_post(
    State(app): State<Arc<App>>,
    seated: Option<Extension<Seated>>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let actor = seated.map(|e| e.0);
    let named = if crate::py::truthy(&p["person"]) {
        python_str(&p["person"])
    } else {
        actor.as_ref().map(|a| a.person.clone()).unwrap_or_default()
    };
    let Some(person) = seat::person_did(Some(&named)) else {
        return answer(400, json!({"error": PERSON_GRAMMAR}));
    };
    let code = s_opt(&p, "code");
    let out = async {
        let mut g = ground(&app).await?;
        // P7 sp8 row 3: the ceremony while no one holds the ground; else oneself (the old code, grave) or a governing seat
        if !seat_live::may_enroll(&g, scope(&app), actor.as_ref(), &person).await? {
            return Err(RoadError::NotConfirmed { rest: false });
        }
        let made = proof_live::enroll(&mut g, &app.cfg.world, &person, code.as_deref()).await?;
        // 0.3.0 A1: a governing seat enrolled another person — that request is the yes to the person's birth
        if let Some(a) = actor.as_ref().filter(|a| a.govern && a.person != person) {
            crate::identities_live::seated(&mut g, &app.cfg.world, &person, &a.person).await?;
        }
        Ok(made)
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

async fn enroll_confirm_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let Some(person) = seat::person_did(p["person"].as_str()) else {
        return answer(403, one_face()); // the code IS the proof, for a person named in the grammar
    };
    let code = s_or(&p, "code", "");
    let out = async {
        let mut g = ground(&app).await?;
        proof_live::confirm_enrollment(&mut g, &app.cfg.world, &person, Some(&code)).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

// ---- the loops' doors (P7 sp4) --------------------------------------------------------

/// P7 sp8: `GET /profile?person=` — the portrait: every live word with its label, the named
/// fields resolved, the slice the bodies read, the clock this ground would use.
async fn profile_door(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
) -> Response {
    let person = seated.person.clone();
    let out = async {
        let g = ground(&app).await?;
        crate::profile_live::portrait(&g, &app.cfg.world, &person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// P7 sp8: `POST /profile {person, text}` — "my name is …" · "I live in …" · "forget about me: …" ·
/// "what do you know about me?" — read by the law; words that say nothing refuse in words (400).
async fn profile_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let person = seated.person.clone();
    let text = s_or(&p, "text", "").trim().to_string();
    if text.is_empty() {
        return answer(
            400,
            json!({"error": "say something about yourself, or ask what I know"}),
        );
    }
    let geocode_it = !matches!(p["geocode"], Value::Bool(false)); // a proof may say no road
    let out = async {
        let mut g = ground(&app).await?;
        crate::profile_live::say(&mut g, &app.cfg.world, &person, &text, None, geocode_it).await
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// P7 sp7: the world card (rule 7 — the same on both doors).
async fn world_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::cells_live::card(
            &g,
            scope(&app),
            &app.cell,
            Some(&app.kernel.did()),
            &app.cfg.world.ns,
            &app.cfg.human_zone,
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// P7 sp7: `POST /seam` — a peer's signed message through every fence, answered in kind.
async fn seam_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let signed = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        app.seam.receive(&mut g, &signed).await
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// The honest glass sp2 (W86): `POST /watches/rest {watch_id}` — a watch RESTED, recorded on
/// its row (rule 11). The word is the watch's author's own or a governing seat's (W69): the
/// governing check is made INSIDE the handler (`desk_live::governs`), the seat's door table
/// untouched (rule 9). 202 `{rested, name, already}` · 404 no such watch · 403 in words.
async fn watches_rest(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let wid = s_or(&p, "watch_id", "");
    let person = seated.person.clone();
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        let author: Option<String> = g
            .client()
            .query_opt(
                "SELECT added_by FROM spine_watches WHERE watch_id = $1 AND scope = $2",
                &[&wid, &sc],
            )
            .await?
            .map(|r| r.get(0));
        let Some(author) = author else {
            return Ok::<_, RoadError>(None);
        };
        if author != person && !desk_live::governs(g.client(), sc, &person).await? {
            return Err(RoadError::Forbidden(
                "a watch rests on its author's word or a governing seat's — yours reads and writes"
                    .into(),
            ));
        }
        monitor::rest_watch(&g, sc, &wid, &person).await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(
            202,
            json!({"rested": wid, "name": v["name"], "already": v["already"]}),
        ),
        Ok(None) => answer(404, json!({"error": "no such watch"})),
        Err(e) => refuse(e),
    }
}

/// The honest glass sp2 (W87): `POST /peers/forget {cell}` — a peer LET GO on a governing
/// seat's word, recorded on its row (rule 11); the governing check made inside the handler.
/// 202 `{forgotten, by}` · 404 no such peer · 403 in words.
async fn peers_forget(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let cell = s_or(&p, "cell", "").trim().to_lowercase();
    let person = seated.person.clone();
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        if !desk_live::governs(g.client(), sc, &person).await? {
            return Err(RoadError::Forbidden(
                "a peer is let go on a governing seat's word — yours reads and writes".into(),
            ));
        }
        crate::cells_live::forget_peer(&g, sc, &cell, &person).await
    }
    .await;
    match out {
        Ok(true) => answer(202, json!({"forgotten": cell, "by": person})),
        Ok(false) => answer(404, json!({"error": "no such peer is named here"})),
        Err(e) => refuse(e),
    }
}

/// P7 sp7: `POST /asks/stop {id}` — a routed ask set to rest here and at its home; sp2 (W86):
/// or a LOCAL ask left waiting, on the asker's or a governing seat's word.
async fn asks_stop(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let id = s_or(&p, "id", "");
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        app.seam.stop_ask(&mut g, &id, &person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// P7 sp7: `POST /world/rehome {to_cell}` — held at the interlock (L2); on the yes the epoch advances.
async fn world_rehome(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let to_cell = s_or(&p, "to_cell", "");
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        let held = crate::cells_live::hold_rehome(
            &mut g,
            &app.cfg.world,
            &to_cell,
            &person,
            s_opt(&p, "session").as_deref(),
        )
        .await?;
        Ok::<_, RoadError>(json!({"held": held, "level": crate::cells_live::REHOME_LEVEL}))
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// `GET /drafts` — Phase 8 sp2: THE DRAFT SHELF — this person's own drafts, and no one else's (AG-9).
async fn drafts_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let person = seated.person.clone();
    let out = async {
        let g = ground(&app).await?;
        let mut drafts = crate::crafts_live::drafts(g.client(), scope(&app), &person).await?;
        // evolution, second piece: a draft's try, beside it
        let ids: Vec<String> = drafts.iter().filter_map(|d| d["draft_id"].as_str().map(str::to_string)).collect();
        let tried = crate::bettering_live::tried_of_draft(&g, scope(&app), &ids).await?;
        for d in drafts.iter_mut() {
            d["tried"] = tried[d["draft_id"].as_str().unwrap_or_default()].clone();
        }
        Ok::<_, RoadError>(json!({"drafts": drafts, "person": person, "kinds": crate::crafts::CRAFT_KINDS}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /drafts {kind, name, body, words?, draft_id?}` (201, routine — no fact) ·
/// `POST /drafts/discard {draft_id}` · `POST /drafts/cut {draft_id, session?}` — THE CUT, a
/// governing seat's word, held at the class's level (202 `{held, level, class, shelf_name, verb, version}`).
async fn drafts_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    uri: axum::http::Uri,
    body: Bytes,
) -> Response {
    let path = uri.path().to_string();
    let p = body_json(&body);
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        match path.as_str() {
            "/drafts" => {
                let body_v = match &p["body"] {
                    Value::String(t) => serde_json::from_str::<Value>(t)
                        .map_err(|_| RoadError::Refused("a draft's body is an object (JSON) — the declaration as it stands".into()))?,
                    Value::Null => json!({}),
                    other => other.clone(),
                };
                let made = crate::crafts_live::save_draft(
                    &mut g, w, &person, &s_or(&p, "kind", ""), &s_or(&p, "name", ""), &body_v,
                    s_opt(&p, "words").as_deref(), s_opt(&p, "draft_id").as_deref(), None,
                    s_opt(&p, "bench").as_deref(),   // sp8: on a bench, or loose
                )
                .await?;
                Ok::<_, RoadError>((201, json!({"draft": made})))
            }
            "/drafts/discard" => {
                let gone = crate::crafts_live::discard_draft(&mut g, w, &person, &s_or(&p, "draft_id", "")).await?;
                if gone {
                    Ok((200, json!({"discarded": true})))
                } else {
                    Ok((404, json!({"error": "no such draft of yours here"})))
                }
            }
            _ => {
                let made = crate::crafts_live::hold_cut(&mut g, w, &person, &s_or(&p, "draft_id", ""), s_opt(&p, "session").as_deref()).await?;
                Ok((202, made))
            }
        }
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /benches` · `GET /benches/:name` — Phase 8 sp8 THE BENCH (canon 0011 §2): the seat's own benches, each whole
/// (its drafts · its experiments since it opened · its seat), the open ones first; one by name, or 404.
async fn benches_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, uri: axum::http::Uri) -> Response {
    let person = seated.person.clone();
    let name = uri.path().trim_start_matches("/benches").trim_start_matches('/').split('/').next().unwrap_or_default().to_string();
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        if name.is_empty() {
            let mut out = vec![];
            for b in crate::benches_live::listing(g.client(), sc, &person, None).await? {
                out.push(crate::benches_live::whole(g.client(), sc, &person, &b).await?);
            }
            return Ok::<_, RoadError>((200, json!({"benches": out, "person": person, "steps": crate::benches::STEPS})));
        }
        match crate::benches_live::get(g.client(), sc, &person, &name).await? {
            Some(b) => Ok((200, json!({"bench": crate::benches_live::whole(g.client(), sc, &person, &b).await?}))),
            None => Ok((404, json!({"error": "no bench of that name under your seat"}))),
        }
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// `POST /benches {name, words?}` (201: opened, or the open one of that name handed back) ·
/// `POST /benches/:name {step?, body?, hold?, words?}` (200: the place kept; `hold: ""` clears it) ·
/// `POST /benches/:name/close {reason?}` (200: let go — drafts discarded, the open experiment declined, the bench closed).
/// All routine (L1) under the seat's person, like a draft's save and discard.
async fn benches_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, uri: axum::http::Uri, body: Bytes) -> Response {
    let path = uri.path().to_string();
    let p = body_json(&body);
    let person = seated.person.clone();
    let segs: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        let sc = scope(&app);
        if segs.len() == 1 {
            let b = crate::benches_live::open_bench(&mut g, w, &person, &s_or(&p, "name", ""), s_opt(&p, "words").as_deref()).await?;
            return Ok::<_, RoadError>((201, json!({"bench": crate::benches_live::whole(g.client(), sc, &person, &b).await?})));
        }
        let name = segs[1].to_string();
        if segs.len() > 2 && segs[2] == "close" {
            return Ok((200, crate::benches_live::close(&mut g, w, &person, &name, s_opt(&p, "reason").as_deref()).await?));
        }
        if segs.len() > 2 && segs[2] == "work" {
            // THE STUDIO sp10 ONE WORD TO WORK: one hold for the chain (L2), a governing seat's word like the cut
            if !desk_live::governs(g.client(), sc, &person).await? {
                return Ok((403, json!({"error": "an agent is put to work on a governing seat's word — yours reads and writes"})));
            }
            return Ok((202, crate::benches_live::hold_work(&mut g, w, &person, &name, s_opt(&p, "session").as_deref()).await?));
        }
        let body_v = p.get("body").filter(|v| v.is_object()).cloned();
        let b = crate::benches_live::move_bench(
            &mut g, w, &person, &name,
            p.get("step").and_then(Value::as_str),
            body_v.as_ref(),
            p.get("hold").and_then(Value::as_str),
            p.get("words").and_then(Value::as_str),
        )
        .await?;
        Ok((200, json!({"bench": crate::benches_live::whole(g.client(), sc, &person, &b).await?})))
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /wear[?component=&kind=|did=]` — Phase 8 sp2: THE WEAR TABLE.
async fn wear_door(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        let mut comp = q.get("component").cloned().unwrap_or_default().trim().to_string();
        if !comp.is_empty() {
            if let Some(k) = q.get("kind").filter(|_| !comp.contains('.')) {
                comp = crate::crafts::craft_name(&comp, k).map_err(RoadError::Refused)?;
            }
            let rows = crate::crafts_live::worn_by(g.client(), sc, &comp).await?;
            let words = crate::crafts::worn_words(&comp, &rows);
            return Ok::<_, RoadError>(json!({"component": comp, "worn_by": rows, "words": words}));
        }
        if let Some(did) = q.get("did") {
            return Ok(json!({"did": did, "wears": crate::crafts_live::wears(g.client(), did).await?}));
        }
        Ok(json!({"wear": crate::crafts_live::wear_table(g.client(), sc).await?,
                  "counts": crate::crafts_live::wear_counts(g.client(), sc).await?}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /levels` — Phase 8 sp1: every level of this universe, root first, with what stands
/// HERE and what is ROLLED up from within it.
async fn levels_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let rows = crate::levels_live::listing(&g, scope(&app)).await?;
        let mode = rows
            .iter()
            .find(|r| r["level"] == "universe")
            .and_then(|r| r["mode"].as_str().map(str::to_string));
        Ok::<_, RoadError>(json!({"universe": scope(&app), "mode": mode, "levels": rows}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `GET /levels/context?path=…` — the cascade at a path (the universe when unsaid).
async fn levels_context(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let target = q
        .get("path")
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| scope(&app).to_string());
    if !crate::levels::ok(&target) || !seat::within(&target, scope(&app)) {
        return answer(
            400,
            json!({"error": format!("{} — got {}", crate::levels::GRAMMAR, crate::levels::py_repr(&target))}),
        );
    }
    let out = async {
        let g = ground(&app).await?;
        crate::levels_live::context(&g, &target).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(RoadError::Refused(words)) if words.ends_with("is not open here") => {
            answer(404, json!({"error": words}))
        }
        Err(e) => refuse(e),
    }
}

/// `POST /levels/open {parent?, level, name, mode?, experiment?, declares?, session?}` — a
/// governing seat's word (the gate's door table says govern); the laws checked now, the act
/// held at L2 (202 `{held, level, class, path}`).
async fn levels_open(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        crate::levels_live::hold_open(
            &mut g,
            &app.cfg.world,
            &p,
            &person,
            s_opt(&p, "session").as_deref(),
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /experiments[?id=|agent=|state=]` — Phase 8 sp4: THE EXPERIMENT — the universe's experiments (one whole by id), the seats.
/// Phase 8 sp9b THE REPLAY (canon 0011 §4b): `GET /hops?ask=…` · `GET /hops?run=…&case=N` — every hop a compiled
/// graph took, in the order the hops began (the body wrote them; the glass plays them at their recorded pace).
async fn hops_door(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let case = q.get("case").and_then(|c| c.parse::<i32>().ok());
        let hops = crate::operating_live::hops_for(
            g.client(),
            scope(&app),
            q.get("ask").map(String::as_str),
            q.get("run").map(String::as_str),
            case,
        )
        .await?;
        Ok::<_, RoadError>(json!({"hops": hops}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

async fn experiments_door(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        if let Some(id) = q.get("id").filter(|i| !i.is_empty()) {
            return match crate::experiments_live::get(g.client(), id).await? {
                Some(x) => Ok::<_, RoadError>((200, json!({"experiment": x, "verdicts": crate::experiments_live::verdicts(g.client(), id).await?}))),
                None => Ok((404, json!({"error": "no such experiment here"}))),
            };
        }
        let agent = q.get("agent").filter(|a| !a.is_empty()).map(String::as_str);
        let state = q.get("state").filter(|a| !a.is_empty()).map(String::as_str);
        Ok((200, json!({"experiments": crate::experiments_live::listing(g.client(), sc, agent, state).await?,
                        "seats": crate::experiments_live::seats(g.client(), sc, None).await?,
                        "reviewers": crate::experiments::REVIEWERS,
                        "empty_slots": {}}))) // Phase 8 sp6: no slot stands empty — the chips review
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// `GET /measurements` — Phase 8 sp5: THE OPERATING STATE's five, measured live.
/// `GET /keychecks` — Phase 8 sp6: THE KEY-CHECK — the proofs the kernel asked of its seated bodies, the tally, the line.
async fn keychecks_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::chips_live::card(g.client(), scope(&app)).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

async fn measurements_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        Ok::<_, RoadError>(json!({"measurements": crate::operating_live::measure(g.client(), scope(&app)).await?,
                                  "target": crate::operating::TARGET,
                                  "latency_classes": {"chat": 30.0, "work": 180.0, "event": 180.0},
                                  "order": crate::operating::MEASUREMENTS}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `GET /includes[?session=]` — who is in this session's crew: the four, and the summoned.
async fn includes_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, Query(q): Query<HashMap<String, String>>) -> Response {
    let sess = q.get("session").filter(|s| !s.is_empty()).map(String::as_str);
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        Ok::<_, RoadError>(json!({"includes": crate::operating_live::includes(g.client(), sc, sess, Some(&seated.person)).await?,
                                  "summoned": crate::operating_live::summoned(g.client(), sc, sess, Some(&seated.person)).await?,
                                  "base": crate::operating::BASE_INCLUDES}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /feedback {ask_id, sign, words?}` (201) — a person's thumb on a reply; routine, recorded.
async fn feedback_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::operating_live::give_feedback(&mut g, &app.cfg.world, &seated.person, &s_or(&p, "ask_id", ""), p["sign"].as_i64().unwrap_or(0), s_opt(&p, "words").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /feedback` — W184: every thumb that came with words and what the review said; a governing seat's read.
async fn feedback_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, Query(q): Query<HashMap<String, String>>) -> Response {
    if !seated.govern {
        return answer(403, json!({"error": "not confirmed"}));
    }
    let out = async {
        let g = ground(&app).await?;
        let limit = q.get("limit").and_then(|n| n.parse::<i64>().ok()).unwrap_or(50);
        crate::operating_live::feedback_list(g.client(), scope(&app), limit).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /identities/probation {name, on, why?}` — 0.3.0 A5b: a governing person puts an agent on probation, or lifts it.
async fn identities_probation_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    if !seated.govern {
        return answer(403, json!({"error": "not confirmed"}));
    }
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::identities_live::set_probation(&mut g, &app.cfg.world, &s_or(&p, "name", ""), truthy(&p["on"]), &seated.person, s_opt(&p, "why").as_deref(), s_opt(&p, "did").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /seconds` — 0.3.0 A5c LEVEL 4: who manages whom and who stands in for whom (a governing seat sees everyone's).
async fn seconds_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::proof_live::seconds_view(&g, scope(&app), &seated.person, seated.govern).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `GET /council` — 0.3.0 A5d LEVEL 5: who is on the council, how many must agree, how long it then waits.
/// `GET /pace` — 0.3.0 B4 THE PACE LEVER: the pace of the built-in agents' checks, for anyone seated.
/// `GET /intakes` — slice 2 THE FRONT DESK: the seated person's requests still being sized, opened, or waiting on their form (`?id=` one).
async fn intakes_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        if let Some(id) = q.get("id").filter(|s| !s.is_empty()) {
            let got = crate::intake_live::get(&g, scope(&app), id).await?.filter(|i| i["person"] == seated.person);
            return Ok::<_, RoadError>(match got {
                Some(v) => (200, json!({"intake": crate::closing_live::with_suggestion(&g, scope(&app), v).await?})),
                None => (404, json!({"error": crate::intake::NO_INTAKE})),
            });
        }
        let mut rows = Vec::new();
        for r in crate::intake_live::waiting(&g, scope(&app), &seated.person).await? {
            rows.push(crate::closing_live::with_suggestion(&g, scope(&app), r).await?); // slice 7: a form says which kept plan it could start from
        }
        Ok((200, json!({"intakes": rows})))
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// `GET /plans` — slice 3 THE PLAN PAGE: the seated person's plans in the making and made; `?intention=` one, whole, its owner's alone.
async fn plans_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        if let Some(id) = q.get("intention").filter(|s| !s.is_empty()) {
            return match crate::planning_live::view(&g, scope(&app), id, &seated.person).await {
                Ok(page) => Ok::<_, RoadError>((200, json!({"page": page}))),
                Err(RoadError::Refused(why)) => Ok((404, json!({"error": why}))),
                Err(e) => Err(e),
            };
        }
        let rows = crate::planning_live::mine(&g, scope(&app), &seated.person).await?;
        let plans: Vec<Value> = rows
            .iter()
            .map(|r| {
                let mut o = json!({});
                for k in ["making_id", "intention_id", "words", "state", "says", "round", "at", "state_at"] {
                    o[k] = r[k].clone();
                }
                o
            })
            .collect();
        Ok((200, json!({"plans": plans})))
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/again` — the owner asks for a plan that could not be written to be written again: `{intention_id}`.
async fn plans_again_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::planning_live::again(&mut g, &app.cfg.world, &s_or(&p, "intention_id", ""), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"page": v})),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/tries/stop` — the owner's stop for the tries of a job that writes a better skill: `{intention_id}`.
/// Every try that is not over is ended and its draft shown as it is. Answers `{stopped, said, page}`.
async fn plans_tries_stop_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let id = s_or(&p, "intention_id", "");
    let out = async {
        let mut g = ground(&app).await?;
        let mut out = crate::bettering_live::stop_tries(&mut g, &app.cfg.world, &id, &seated.person).await?;
        out["page"] = crate::planning_live::view(&g, scope(&app), &id, &seated.person).await?;
        Ok::<_, RoadError>(out)
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/approve` — the owner asks to approve the plan for a job: `{intention_id, session?}`. The
/// approval is held for their yes (`{held, level, covered, at_the_moment}`), answered like any held act.
async fn plans_approve_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let sess = p["session"].as_str().filter(|x| !x.is_empty()).map(str::to_string);
    let out = async {
        let mut g = ground(&app).await?;
        crate::planning_live::approve(&mut g, &app.cfg.world, &s_or(&p, "intention_id", ""), &seated.person, sess.as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// `GET /plans/picture?intention=&at=` — the work on a job as boxes and arrows: now, or as it stood at a past moment. Its owner's alone.
async fn plans_picture_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, Query(q): Query<HashMap<String, String>>) -> Response {
    let one = q.get("intention").cloned().unwrap_or_default();
    let at = q.get("at").cloned().filter(|a| !a.is_empty());
    let out = async {
        let g = ground(&app).await?;
        crate::delivery_live::view(&g, &app.cfg.world.scope, &one, &seated.person, at.as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"picture": v})),
        Err(RoadError::Refused(e)) => answer(404, json!({"error": e})),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/objective/again` — `{intention_id, key}`: an objective that ended without being done goes back to not started.
async fn plans_objective_again_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::delivery_live::again(&mut g, &app.cfg.world.scope, &s_or(&p, "intention_id", ""), &s_or(&p, "key", ""), &seated.person, p["words"].as_str()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"picture": v})),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/check` — `{intention_id, key, n, shows}`: the owner says whether they see one line that waits for them.
async fn plans_check_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let g = ground(&app).await?;
        crate::delivery_live::check_line(&g, &app.cfg.world.scope, &s_or(&p, "intention_id", ""), &s_or(&p, "key", ""), p["n"].as_i64().unwrap_or(0), crate::py::truthy(&p["shows"]), &seated.person)
            .await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"picture": v})),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/accept` — `{intention_id, key}`: the owner accepts an objective a check did not see done. Answers 202 with the held question.
async fn plans_accept_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::delivery_live::accept(&mut g, &app.cfg.world, &s_or(&p, "intention_id", ""), &s_or(&p, "key", ""), &seated.person, s_opt(&p, "session").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// `GET /gaps?intention=` — slice 6: what a job lacks, and where each stands. Its owner's alone.
async fn gaps_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, Query(q): Query<HashMap<String, String>>) -> Response {
    let one = q.get("intention").cloned().unwrap_or_default();
    let scope = &app.cfg.world.scope;
    let out = async {
        let g = ground(&app).await?;
        match crate::planning_live::get(&g, scope, &one).await? {
            None => Err(RoadError::Refused(crate::gaps::NO_GAP.to_string())),
            Some(m) if m["person"] != json!(seated.person) => Err(RoadError::Refused(crate::gaps::NOT_YOURS.to_string())),
            Some(_) => crate::gaps_live::listing(&g, scope, &one).await,
        }
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"gaps": v})),
        Err(RoadError::Refused(e)) => answer(404, json!({"error": e})),
        Err(e) => refuse(e),
    }
}

/// `GET /closes` — slice 7 CLOSE AND LEARN: the seated person's closed jobs, the newest first, and their sum.
async fn closes_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::closing_live::mine(&g, scope(&app), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `GET /saved` — the plans the seated person kept for next time (the latest version of each name).
async fn saved_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::closing_live::saved(&g, scope(&app), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"saved": v.iter().map(crate::closing_live::shown).collect::<Vec<Value>>()})),
        Err(e) => refuse(e),
    }
}

/// `POST /saved/keep` — `{intention_id, name}`: the owner keeps a closed job's plan for next time.
async fn saved_keep_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::closing_live::keep(&mut g, &app.cfg.world, &s_or(&p, "intention_id", ""), &p["name"], &seated.person, s_opt(&p, "session").as_deref()).await
    }
    .await;
    match out {
        Ok(v) if !v["held"].is_null() => answer(202, v), // row 13: much depends on the job, so the keeping waits for the owner's yes
        Ok(v) => answer(200, json!({"saved": crate::closing_live::shown(&v)})),
        Err(e) => refuse(e),
    }
}

/// `POST /saved/back` — `{saved_id}`: the owner puts a kept plan the kernel set aside back, so it is offered again.
async fn saved_back_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let g = ground(&app).await?;
        crate::closing_live::back(&g, scope(&app), &s_or(&p, "saved_id", ""), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"saved": crate::closing_live::shown(&v)})),
        Err(e) => refuse(e),
    }
}

/// `POST /saved/evolve` — `{saved_id}`: the owner sends a kept plan that was set aside to be written again. A job of theirs is opened.
async fn saved_evolve_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::closing_live::evolve(&mut g, &app.cfg.world, &s_or(&p, "saved_id", ""), &seated.person, s_opt(&p, "session").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"saved": crate::closing_live::shown(&v), "job": v["job"]})),
        Err(e) => refuse(e),
    }
}

/// `POST /saved/drop` — `{saved_id}`: the owner stops a kept plan from being offered. It stays on the record.
async fn saved_drop_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let g = ground(&app).await?;
        crate::closing_live::drop_saved(&g, scope(&app), &s_or(&p, "saved_id", ""), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"saved": crate::closing_live::shown(&v)})),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/better` — `{intention_id, key}`: the job's owner asks for a better version from one
/// finished step, whether or not it went badly (evolution, third piece). Answers `{child, said, page}`.
async fn plans_better_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let id = s_or(&p, "intention_id", "");
    let out = async {
        let mut g = ground(&app).await?;
        let mut out = crate::bettering_live::ask_for(&mut g, &app.cfg.world, &id, &s_or(&p, "key", ""), &seated.person).await?;
        out["page"] = crate::planning_live::view(&g, scope(&app), &id, &seated.person).await?;
        Ok::<_, RoadError>(out)
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `GET /evolution/parked` — the seated person's parked list, the newest first, and what each item waits for.
async fn evolution_parked_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::learning_live::listing(&g, scope(&app), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"parked": v, "tries_max": crate::learning::TRIES_MAX, "per_day": crate::learning::PER_DAY})),
        Err(e) => refuse(e),
    }
}

/// `POST /evolution/parked/wake` · `/evolution/parked/stop` · `/evolution/parked/park` — `{park_id}`: its owner tries a parked item
/// again now, stops it, or parks it again. Answers what was said and the list as it now stands.
async fn evolution_parked_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, uri: axum::http::Uri, body: Bytes) -> Response {
    let p = body_json(&body);
    let id = s_or(&p, "park_id", "");
    let out = async {
        let mut g = ground(&app).await?;
        let mut out = match uri.path() {
            "/evolution/parked/wake" => crate::learning_live::wake(&mut g, &app.cfg.world, &id, &seated.person).await?,
            "/evolution/parked/stop" => crate::learning_live::stop(&mut g, &app.cfg.world, &id, &seated.person).await?,
            _ => crate::learning_live::park_again(&g, scope(&app), &id, &seated.person).await?,
        };
        out["parked"] = json!(crate::learning_live::listing(&g, scope(&app), &seated.person).await?);
        Ok::<_, RoadError>(out)
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /services/serves` — `{name, serves}`: the owner says a tool server serves documents, or the web.
async fn services_serves_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let g = ground(&app).await?;
        crate::learning_live::set_serves(&g, scope(&app), &s_or(&p, "name", ""), &s_or(&p, "serves", ""), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /gaps/send` — `{gap_id}`: the owner asks for something a job lacks to be built. A job is opened under theirs.
async fn gaps_send_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::gaps_live::send(&mut g, &app.cfg.world, &s_or(&p, "gap_id", ""), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"gap": v})),
        Err(e) => refuse(e),
    }
}

/// `POST /plans/refuse` — the owner sends the proposed plan back: `{intention_id, words?}`.
async fn plans_refuse_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::planning_live::send_back(&mut g, &app.cfg.world, &s_or(&p, "intention_id", ""), &seated.person, p["words"].as_str()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"page": v})),
        Err(e) => refuse(e),
    }
}

/// `POST /intakes/answer` — the person answers IntentOps's form, once: `{intake_id, answers, characteristics?}`.
async fn intakes_answer_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::intake_live::answer(&mut g, &app.cfg.world, &s_or(&p, "intake_id", ""), &seated.person, &p["answers"], &p["characteristics"], p["saved"].as_str()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"intake": v})),
        Err(e) => refuse(e),
    }
}

async fn intakes_again_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        crate::intake_live::again(&mut g, &app.cfg.world, &s_or(&p, "intake_id", ""), &seated.person).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"intake": v})),
        Err(e) => refuse(e),
    }
}

async fn pace_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::proof_live::pace_view(&g, scope(&app)).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

async fn council_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        crate::proof_live::council_view(&g, scope(&app)).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

fn int_or_none(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

/// How long a stand-in is asked for, in seconds from now: `days`, or `until` (a date or a time, UTC).
async fn standin_secs(g: &crate::ground::Ground, p: &Value) -> Option<f64> {
    match &p["days"] {
        Value::Number(n) => return n.as_f64().map(|d| d * 86400.0),
        Value::String(s) if !s.trim().is_empty() => return s.trim().parse::<f64>().ok().map(|d| d * 86400.0),
        _ => {}
    }
    let mut raw = p["until"].as_str().unwrap_or_default().trim().to_string();
    if raw.is_empty() {
        return None;
    }
    if raw.len() == 10 {
        raw.push_str("T23:59:59");
    }
    let tail = raw.get(10..).unwrap_or_default();
    let zoned = raw.ends_with('Z') || tail.contains('+') || tail.contains('-');
    let sql = if zoned {
        "SELECT EXTRACT(EPOCH FROM ($1::text::timestamptz - now()))::float8"
    } else {
        "SELECT EXTRACT(EPOCH FROM (($1::text::timestamp AT TIME ZONE 'UTC') - now()))::float8"
    };
    g.client().query_one(sql, &[&raw]).await.ok().map(|r| r.get(0))
}

/// `POST /managers` · `/standins` · `/standins/end` · `/devices/remove-other` — 0.3.0 A5c LEVEL 4: the second person's records.
async fn seconds_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, uri: axum::http::Uri, body: Bytes) -> Response {
    let p = body_json(&body);
    let sess = s_opt(&p, "session");
    let path = uri.path().to_string();
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        match path.as_str() {
            "/managers" => crate::proof_live::hold_manager(&mut g, w, &seated.person, &s_or(&p, "person", ""), s_opt(&p, "manager").as_deref(), sess.as_deref()).await,
            "/standins" => {
                let secs = standin_secs(&g, &p).await;
                crate::proof_live::hold_standin(&mut g, w, &seated.person, &s_or(&p, "standin", ""), secs, sess.as_deref()).await
            }
            "/council" => {
                let members: Vec<String> = p["members"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
                crate::proof_live::hold_council(&mut g, w, &seated.person, &members, int_or_none(&p["need"]), int_or_none(&p["wait_s"]), sess.as_deref()).await
            }
            "/pace" => crate::proof_live::hold_pace(&mut g, w, &seated.person, &s_or(&p, "pace", ""), sess.as_deref()).await,
            "/devices/remove-other" => {
                crate::proof_live::hold_device_removal(&mut g, w, &seated.person, &s_or(&p, "person", ""), s_opt(&p, "device").as_deref(), sess.as_deref()).await
            }
            _ => crate::proof_live::standin_end(&mut g, w, &seated.person).await,
        }
    }
    .await;
    match out {
        Ok(v) => answer(if path == "/standins/end" { 200 } else { 202 }, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /detections` — 0.3.0 A5a THE DETECTIONS BOOK: everything the approval rules stopped, for a governing seat.
async fn detections_door(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>) -> Response {
    if !seated.govern {
        return answer(403, json!({"error": "not confirmed"}));
    }
    let out = async {
        let g = ground(&app).await?;
        crate::origin_live::detections(&g, scope(&app), 200).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /detections/seen {upto?}` — a governing person marks what they were shown as seen (nothing is removed).
async fn detections_seen_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    if !seated.govern {
        return answer(403, json!({"error": "not confirmed"}));
    }
    let p = body_json(&body);
    let out = async {
        let g = ground(&app).await?;
        crate::origin_live::detections_seen(&g, scope(&app), &seated.person, s_opt(&p, "upto").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(_) => answer(400, json!({"error": "I could not read that time. Say \"read detections\" again, then \"detections seen\"."})),
    }
}

/// `POST /summon {name, summon?: bool, session?}` (201) — a summonable body into the session's crew, or out of it.
async fn summon_post(State(app): State<Arc<App>>, Extension(seated): Extension<Seated>, body: Bytes) -> Response {
    let p = body_json(&body);
    let on = match p.get("summon") {
        None => true,
        Some(v) => truthy(v),
    };
    let out = async {
        let mut g = ground(&app).await?;
        crate::operating_live::summon(&mut g, &app.cfg.world, &seated.person, &s_or(&p, "name", ""), s_opt(&p, "session").as_deref(), on).await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `GET /seats` — the promoted agents' seats.
async fn seats_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        Ok::<_, RoadError>(json!({"seats": crate::experiments_live::seats(g.client(), scope(&app), None).await?,
                                  "ladder": crate::experiments::LADDER}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// `POST /experiments/promote {experiment_id, at?, session?}` (202, held) · `POST /experiments/decline {experiment_id, reason?}`
/// (200) — a governing seat's acts, the word checked here (the door table of `seat.rs` untouched, rule 9).
async fn experiments_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    uri: axum::http::Uri,
    body: Bytes,
) -> Response {
    let path = uri.path().to_string();
    let p = body_json(&body);
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        if !desk_live::governs(g.client(), &w.scope, &person).await? {
            return Err(RoadError::Forbidden(crate::experiments::GOVERN_ONLY_ACT.into()));
        }
        let xid = s_or(&p, "experiment_id", "");
        if path == "/experiments/decline" {
            let made = crate::experiments_live::decline(&mut g, w, &person, &xid, s_opt(&p, "reason").as_deref()).await?;
            return Ok::<_, RoadError>((200, made));
        }
        let made = crate::experiments_live::hold_promote(&mut g, w, &person, &xid, s_opt(&p, "at").as_deref(), s_opt(&p, "session").as_deref()).await?;
        Ok((202, made))
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

/// `POST /bodies/rest|decommission|restore {name, session?}` — the decom ladder's rungs, each the kernel's held act.
async fn bodies_rung(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    uri: axum::http::Uri,
    body: Bytes,
) -> Response {
    let path = uri.path().to_string();
    let p = body_json(&body);
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        // 0.3.0 A5b (JB's lock): removal is the owner's alone; W196: said to everyone who is not the owner
        if path == "/bodies/decommission" && crate::seat_live::owner(&g, &w.scope).await?.as_deref() != Some(person.as_str()) {
            return Err(RoadError::Forbidden(crate::experiments::OWNER_ONLY_DECOM.into()));
        }
        if !desk_live::governs(g.client(), &w.scope, &person).await? {
            return Err(RoadError::Forbidden(crate::experiments::GOVERN_ONLY_ACT.into()));
        }
        let tool = match path.as_str() {
            "/bodies/rest" => crate::experiments::REST_TOOL,
            "/bodies/decommission" => crate::experiments::DECOM_TOOL,
            _ => crate::experiments::RESTORE_TOOL,
        };
        let name = s_or(&p, "name", "").trim().to_lowercase();
        crate::experiments_live::hold_rung(&mut g, w, &person, &name, tool, s_opt(&p, "session").as_deref()).await
    }
    .await;
    match out {
        Ok(v) => answer(202, v),
        Err(RoadError::Refused(words)) => answer(400, json!({"error": words})),
        Err(e) => refuse(e),
    }
}

async fn monitor_door(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    // W200: the page's timer asks for the held reading (`?held=1`); a plain knock reads fresh, as it always did
    let take_held = q.get("held").is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes"));
    let out = async {
        let g = ground(&app).await?;
        if take_held {
            monitor::snapshot_held(&g, &app.cfg.world).await
        } else {
            monitor::snapshot(&g, &app.cfg.world, true).await
        }
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// The card's side B: every schedule this runner runs, by kind.
async fn schedules_door(State(app): State<Arc<App>>, Path(runner): Path<String>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        scheduler::for_runner(&g, scope(&app), &runner).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// A human schedule lands: `{runner, text, every_s >= 5}`.
async fn schedules_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let runner = s_or(&p, "runner", "");
    let text = s_or(&p, "text", "").trim().to_string();
    let every = p["every_s"]
        .as_i64()
        .or_else(|| p["every_s"].as_f64().map(|f| f as i64))
        .or_else(|| p["every_s"].as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(0);
    if runner.is_empty() || text.is_empty() || every < 5 {
        return answer(
            400,
            json!({"error": "a schedule is {runner, text, every_s >= 5}"}),
        );
    }
    let person = seated.person.clone();
    let out = async {
        let mut g = ground(&app).await?;
        scheduler::add(
            &mut g,
            scope(&app),
            &runner,
            "human",
            &text,
            every,
            &person,
            None,
        )
        .await
    }
    .await;
    match out {
        Ok(sid) => answer(201, json!({"schedule_id": sid})),
        Err(e) => refuse(e),
    }
}

/// The human's stop of a schedule: recorded, never a delete; a kernel one refuses.
async fn schedules_rest(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    let p = body_json(&body);
    let person = seated.person.clone();
    let sid = s_or(&p, "schedule_id", "");
    let out = async {
        let g = ground(&app).await?;
        scheduler::rest(&g, scope(&app), &sid, &person).await
    }
    .await;
    match out {
        Ok(true) => answer(202, json!({"rested": python_str(&p["schedule_id"])})),
        Ok(false) => answer(404, json!({"error": "no such schedule"})),
        Err(e) => refuse(e),
    }
}

/// The world checks, read off the ground; the last harness run beside them.
async fn harness_door(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        let w = &app.cfg.world;
        let every_s = stable_live::mind_check_s();
        // THE HARNESS DOOR CURE (2026-10-09): the ground's nine live; the gateway's two are the keeper's reading with
        // its age — `?now=1` runs all eleven live (the walk's and the proofs' word)
        let live = q.get("now").is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes"));
        let ground_checks = harness::ground_checks(&g, sc).await?;
        let (gateway_checks, as_of) = if live {
            (refresh_gateway_checks(&g, w, &app.gateway, &app.gateway_checks).await?, json!({"live": true, "age_s": 0.0, "every_s": every_s}))
        } else {
            let held = app.gateway_checks.read().await.clone();
            match held {
                Some((at, checks)) => {
                    let age_s = at.elapsed().map(|d| d.as_secs_f64()).unwrap_or(0.0);
                    let iso = crate::world::isoformat(at);
                    (harness::as_of(checks, &iso, age_s, every_s), json!({"live": false, "checked_at": iso, "age_s": age_s, "every_s": every_s,
                                                                           "words": harness::as_of_words(age_s, every_s)}))
                }
                None => {
                    // W200: no person's knock pays for the gateway reading. The kernel takes it itself (at
                    // light, and again here if that has not landed); until then the two say "not read yet".
                    first_gateway_reading(&app);
                    (harness::pending(), json!({"live": false, "pending": true, "every_s": every_s, "words": harness::PENDING_WORDS}))
                }
            }
        };
        let ch = harness::assemble(ground_checks, gateway_checks);
        let ok = ch.iter().all(|c| c["ok"] == json!(true));
        Ok::<_, RoadError>(
            json!({"checks": ch, "ok": ok, "as_of": as_of, "last": monitor::last_harness(&g, sc).await?}),
        )
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// P7 sp6: a mind's run OVER THE RAIL — the kernel asks the body to run its
/// golden cases as this run id; the run's row answers (200), or 202 while the
/// body still works. A body not here: 404, as the Python door says.
async fn harness_run(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let template = s_or(&p, "template", "librarian");
    let out = async {
        let g = ground(&app).await?;
        let w = &app.cfg.world;
        // Phase 8 sp2: the golden set is a component — the shelf's first, the file as the fallback
        let cases = crate::crafts_live::golden_for(g.client(), &w.scope, &template, &app.cfg.spine).await?;
        let rid = harness::run_over_rail(&g, w, &template, &cases, s_opt(&p, "arm").as_deref(), None).await?;
        match harness::wait_run(&g, &rid, Duration::from_secs(90)).await? {
            Some(row) => Ok::<_, RoadError>((200, row)),
            None => Ok((202, json!({"run_id": rid, "template": template, "running": true,
                                    "words": format!("{template} is still running its {} golden cases — the run lands as {rid}; the Monitoring shows it when it does", cases.len())}))),
        }
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(RoadError::Refused(w)) if w == "no such body" => answer(404, json!({"error": w})),
        Err(e) => refuse(e),
    }
}

/// P6.5 sp3's A/B with model ARMS, over the rail: the same golden cases against two or more minds.
async fn harness_ab(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let template = s_or(&p, "template", "librarian");
    let arms: Vec<String> = p["arms"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(python_str)
                .filter(|s| !s.trim().is_empty())
                .collect()
        })
        .unwrap_or_default();
    if arms.len() < 2 {
        return answer(
            400,
            json!({"error": "an A/B run names two or more minds as arms"}),
        );
    }
    let out = async {
        let g = ground(&app).await?;
        harness::ab(
            &g,
            &app.cfg.world,
            &template,
            &arms,
            Duration::from_secs(120),
        )
        .await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(RoadError::Refused(w)) if w == "no such body" => answer(404, json!({"error": w})),
        Err(e) => refuse(e),
    }
}

// ---- the machine join desk (P7 sp8 row 3b) --------------------------------------------------

/// `POST /join {did, name, role, public_key, template_hash, policy_hash, ticket?}` — a body asks
/// to join and is challenged in the same breath (201: `{id, status: challenged, nonce, words}`).
async fn join_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let out = async {
        let mut g = ground(&app).await?;
        desk_live::ask(&mut g, &app.cfg.world, &p).await
    }
    .await;
    match out {
        Ok(v) => answer(201, v),
        Err(e) => refuse(e),
    }
}

/// `POST /join/prove {id, did, sig}` — the proof over the desk's own nonce (200: the join's
/// word — done on a standing word, staged for a governing seat's click, or denied).
async fn join_prove(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let (id, did) = (s_or(&p, "id", ""), s_or(&p, "did", ""));
    let sig = p["sig"].clone();
    let out = async {
        let mut g = ground(&app).await?;
        let manifest: Option<&dyn desk_live::Manifest> =
            app.bodies.as_deref().map(|b| b as &dyn desk_live::Manifest);
        desk_live::prove(&mut g, &app.cfg.world, manifest, &id, &did, &sig).await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(200, v),
        Ok(None) => answer(404, desk::refused()),
        Err(e) => refuse(e),
    }
}

/// `GET /join/<id>` — the join's status in the desk's words (never the lease).
async fn join_door(State(app): State<Arc<App>>, Path(id): Path<String>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        desk_live::status(&g, &app.cfg.world, &id).await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(200, v),
        Ok(None) => answer(404, desk::refused()),
        Err(e) => refuse(e),
    }
}

/// `POST /join/lease {id, did, sig}` — the admitted body collects its lease with the same key
/// (200: `{lease, wire, lease_id, expiry, admitted_by, words}`); any other knock wears the one face.
async fn join_lease(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let (id, did) = (s_or(&p, "id", ""), s_or(&p, "did", ""));
    let sig = p["sig"].clone();
    let out = async {
        let mut g = ground(&app).await?;
        desk_live::collect(&mut g, &app.cfg.world, &app.kernel, &id, &did, &sig).await
    }
    .await;
    match out {
        Ok(Some(v)) => answer(200, v),
        Ok(None) => answer(404, desk::refused()),
        Err(e) => refuse(e),
    }
}

/// `GET /join` — the desk as a seated person reads it: every join asked of this world, newest first.
async fn desk_door(State(app): State<Arc<App>>, Extension(_seated): Extension<Seated>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        desk_live::list(&g, &app.cfg.world, 50).await
    }
    .await;
    match out {
        Ok(v) => answer(200, json!({"joins": v, "lease_days": desk::lease_days()})),
        Err(e) => refuse(e),
    }
}

// ---- the bodies' seam (P7 sp6) ------------------------------------------------------------

/// A spawned body's words as they form: `{ref, text}` → the feed's delta frame (display only).
async fn delta_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let r#ref = s_or(&p, "ref", "");
    let text = s_or(&p, "text", "");
    if r#ref.is_empty() || text.is_empty() {
        return answer(400, json!({"error": "a delta is {ref, text}"}));
    }
    app.feed.publish_delta(&r#ref, &text);
    StatusCode::NO_CONTENT.into_response()
}

/// Every body this kernel seats, as the kernel sees it (the ground's leases say alive).
async fn bodies_door(State(app): State<Arc<App>>) -> Response {
    match &app.bodies {
        Some(b) => answer(
            200,
            json!({"mode": "crew", "spine": app.cfg.spine.display().to_string(), "bodies": b.view()}),
        ),
        None => answer(
            200,
            json!({"mode": "none", "spine": app.cfg.spine.display().to_string(), "bodies": [],
                                   "words": "this kernel seats no bodies — the Python Bridge's serve from their benches (SPINE_BODIES=none)"}),
        ),
    }
}

/// The human's lever: a parked or refused body is tried again.
async fn bodies_restart(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let p = body_json(&body);
    let name = s_or(&p, "name", "").trim().to_lowercase();
    let Some(b) = &app.bodies else {
        return answer(
            400,
            json!({"error": "this kernel seats no bodies (SPINE_BODIES=none)"}),
        );
    };
    match b.restart(&name) {
        Ok(v) => answer(202, v),
        Err(e) => refuse(e),
    }
}

/// The Stable's read: every LLM with its deal, health and spend; the assignments; the gateway.
async fn minds_door(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let sc = scope(&app);
        let minds: Vec<Value> = stable_live::stalls(&g, sc)
            .await?
            .into_iter()
            .map(|mut r| {
                r["words"] = json!(crate::stable::stall_words(&r));
                r
            })
            .collect();
        Ok::<_, RoadError>(json!({"minds": minds, "assignments": stable_live::assignments(g.client(), sc).await?,
                                  "gateway": {"base": app.gateway.base, "ready": app.gateway.ready().await}}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

async fn minds_spend(State(app): State<Arc<App>>) -> Response {
    let out = async {
        let g = ground(&app).await?;
        stable_live::spend(&g).await
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// A body's gauge, by name.
async fn minds_fuel(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    let name = q.get("name").cloned().unwrap_or_default();
    let out = async {
        let g = ground(&app).await?;
        let Some(did) = services_live::did_of_body(g.client(), scope(&app), &name).await? else {
            return Ok::<_, RoadError>((404, json!({"error": format!("no body named {} is joined here", crate::py::repr_str(&name))})));
        };
        let gw = if app.gateway.ready().await { Some(&app.gateway) } else { None };
        Ok((200, json!({"name": name, "fuel": stable_live::fuel(&g, scope(&app), gw, &did).await?})))
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

async fn minds_search(State(app): State<Arc<App>>, Query(q): Q) -> Response {
    let out = async {
        let g = ground(&app).await?;
        let rows = stable_live::search(
            &g,
            scope(&app),
            q.get("q").map(String::as_str),
            q.get("klass").map(String::as_str).filter(|k| !k.is_empty()),
            q.get("max_in_per_m").and_then(|v| v.parse().ok()),
            q.get("modality")
                .map(String::as_str)
                .filter(|m| !m.is_empty()),
        )
        .await?;
        let minds: Vec<Value> = rows
            .into_iter()
            .map(|mut r| {
                r["words"] = json!(crate::stable::stall_words(&r));
                r
            })
            .collect();
        Ok::<_, RoadError>(json!({"minds": minds}))
    }
    .await;
    match out {
        Ok(v) => answer(200, v),
        Err(e) => refuse(e),
    }
}

/// The Stable's acts — the held ones hold at the interlock (L2); check and restore run at once.
async fn minds_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    uri: axum::http::Uri,
    body: Bytes,
) -> Response {
    let path = uri.path().to_string();
    let p = body_json(&body);
    let person = seated.person.clone();
    let session = s_opt(&p, "session");
    let name = s_or(&p, "name", "").trim().to_lowercase();
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        let ready = app.gateway.ready().await;
        let gw = if ready { Some(&app.gateway) } else { None };
        match path.as_str() {
            "/minds/check" => {
                let checked = if name.is_empty() {
                    services_live::check_all(&mut g, w, gw, Some("mind"), &person).await?
                } else {
                    vec![services_live::check(&mut g, w, gw, &name, &person).await?]
                };
                let ok = checked.iter().all(|c| c["ok"] == json!(true));
                Ok::<_, RoadError>((200, json!({"checked": checked, "ok": ok})))
            }
            "/minds/restore" => {
                let made = stable_live::restore_mind(&mut g, w, gw, &name, &person).await?;
                Ok((201, json!({"service": made})))
            }
            "/minds/retire" => {
                let held = services_live::hold_retire(&mut g, w, &name, &person, session.as_deref()).await?;
                Ok((202, json!({"held": held, "level": services_live::RETIRE_LEVEL, "class": services_live::RETIRE_CLASS})))
            }
            _ => {
                let (tool, args) = match path.as_str() {
                    "/minds" => {
                        let d = stable_live::deal_from(&p)?;
                        (crate::stable::REGISTER_TOOL, json!({"name": name, "deal": d}))
                    }
                    "/minds/assign" => (
                        crate::stable::ASSIGN_TOOL,
                        json!({"subject": s_or(&p, "subject", "*"), "klass": s_or(&p, "klass", crate::stable::ANY),
                               "stall": if crate::py::truthy(&p["stall"]) { python_str(&p["stall"]) } else { name.clone() }}),
                    ),
                    "/minds/unassign" => (
                        crate::stable::UNASSIGN_TOOL,
                        json!({"subject": s_or(&p, "subject", "*"), "klass": s_or(&p, "klass", crate::stable::ANY)}),
                    ),
                    _ => {
                        let who = if crate::py::truthy(&p["subject"]) { python_str(&p["subject"]) } else { name.clone() };
                        let Some(did) = services_live::did_of_body(g.client(), &w.scope, &who).await? else {
                            return Ok((404, json!({"error": format!("no body named {} is joined here", crate::py::repr_str(&who))})));
                        };
                        let usd = p["usd"].as_f64().or_else(|| p["usd"].as_str().and_then(|s| s.parse().ok())).unwrap_or(1.0);
                        (crate::stable::REFILL_TOOL, json!({"did": did, "name": who, "usd": usd}))
                    }
                };
                let text = stable_live::words_for(tool, &args);
                let held = stable_live::hold(&mut g, w, tool, args, &text, &person, session.as_deref()).await?;
                Ok((202, json!({"held": held, "level": crate::stable::level_of(tool), "class": crate::stable::ACT_CLASS})))
            }
        }
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// The shelf's doors — the owner's, plain words (P6.5 sp1 · sp2).
async fn services_post(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    uri: axum::http::Uri,
    body: Bytes,
) -> Response {
    let path = uri.path().to_string();
    let p = body_json(&body);
    let person = seated.person.clone();
    let name = s_or(&p, "name", "").trim().to_string();
    let secrets: Vec<String> = p["secrets_with"]
        .as_array()
        .map(|a| a.iter().map(python_str).collect())
        .unwrap_or_default();
    let placement = p.get("placement").filter(|v| crate::py::truthy(v));
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        match path.as_str() {
            "/services/mcp" => {
                // decision 1 (JB, 2026-12-31): only a tool that was named goes on the shelf
                let take = p.get("tools").and_then(crate::mcp::take_of).unwrap_or_default();
                // JB, 2027-01-01: held for the code or the passkey; before, it ran at once
                let held = crate::mcp_live::hold_register(&mut g, w, &name, &s_or(&p, "locator", ""), &person, &take, &secrets, placement, p["session"].as_str().filter(|s| !s.is_empty())).await?;
                Ok::<_, RoadError>((202, json!({"held": held, "level": crate::proof::PROVED_LEVEL, "class": "consequential"})))
            }
            "/services" => {
                let made = services_live::register(&mut g, w, &name, &s_or(&p, "kind", ""), &p["manifest"], &person, placement, &secrets).await?;
                // 0.3.0 A1: the seated request is the yes to this birth
                crate::identities_live::seated_service(&mut g, w, made["name"].as_str().unwrap_or_default(), &person).await?;
                Ok((201, json!({"service": made})))
            }
            "/services/version" => {
                let made = services_live::version(&mut g, w, &name, &p["manifest"], &person).await?;
                Ok((200, json!({"service": made})))
            }
            "/services/check" => {
                let ready = app.gateway.ready().await;
                let gw = if ready { Some(&app.gateway) } else { None };
                let checked = if name.is_empty() {
                    services_live::check_all(&mut g, w, gw, s_opt(&p, "kind").as_deref(), &person).await?
                } else {
                    vec![services_live::check(&mut g, w, gw, &name, &person).await?]
                };
                let ok = checked.iter().all(|c| c["ok"] == json!(true));
                Ok((200, json!({"checked": checked, "ok": ok})))
            }
            "/services/retire" => {
                let held = services_live::hold_retire(&mut g, w, &name, &person, s_opt(&p, "session").as_deref()).await?;
                Ok((202, json!({"held": held, "level": services_live::RETIRE_LEVEL, "class": services_live::RETIRE_CLASS})))
            }
            _ => {
                // W71 (walk #19, 2026-09-27): ONE restore law — "restore the gemma mind" through the
                // shelf's door left the ladder registered and the gateway without its entry
                // ("Invalid model name"); a restored mind's entry is written back, as /minds/restore does
                let ready = app.gateway.ready().await;
                let gw = if ready { Some(&app.gateway) } else { None };
                let made = stable_live::restore_mind(&mut g, w, gw, &name, &person).await?;
                Ok((201, json!({"service": made})))
            }
        }
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

/// Rule 11: the stop — and its reverse (W20). ANY intention's stop is grave
/// (W5): a bare one is HELD for the code (the kernel's: code, then master).
async fn intentions_act(app: Arc<App>, seated: Seated, p: Value, restart: bool) -> Response {
    let person = seated.person.clone();
    let iid = {
        let v = s_or(&p, "intention_id", "");
        if v.is_empty() {
            s_or(&p, "ref", "")
        } else {
            v
        }
    };
    let verb = if restart { "restart" } else { "stop" };
    let out = async {
        let mut g = ground(&app).await?;
        let w = &app.cfg.world;
        // W198: the kernel's own intentions are a governing person's to ask about
        if let Some(it) = intent_live::get(&g, &w.scope, &iid).await? {
            if !crate::proof::may_ask_stop(it["kind"].as_str(), desk_live::governs(g.client(), &w.scope, &person).await?) {
                return Err(RoadError::Forbidden(crate::proof::KERNEL_GOVERN_ONLY.into()));
            }
        }
        let made = if restart {
            intent_live::restart(&mut g, w, &iid, &person, None, None).await
        } else {
            intent_live::stop(&mut g, w, &iid, &person, None, None).await
        };
        match made {
            Ok(Some(v)) => Ok((202, json!({"intention": v}))),
            Ok(None) => Ok((404, json!({"error": "no such intention"}))),
            Err(RoadError::ProofRequired {
                level,
                what,
                needs_code,
            }) => {
                let held = proof_live::hold_kernel_act(
                    &mut g,
                    w,
                    &what,
                    &person,
                    &format!("intent.{verb}"),
                    json!({"intention_id": iid}),
                    level,
                    s_opt(&p, "session").as_deref(),
                    "grave",
                    needs_code,
                )
                .await?;
                Ok((
                    202,
                    json!({"held": held, "level": level, "needs_code": needs_code}),
                ))
            }
            Err(e) => Err(e),
        }
    }
    .await;
    match out {
        Ok((code, v)) => answer(code, v),
        Err(e) => refuse(e),
    }
}

async fn intentions_stop(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    intentions_act(app, seated, body_json(&body), false).await
}

async fn intentions_restart(
    State(app): State<Arc<App>>,
    Extension(seated): Extension<Seated>,
    body: Bytes,
) -> Response {
    intentions_act(app, seated, body_json(&body), true).await
}
