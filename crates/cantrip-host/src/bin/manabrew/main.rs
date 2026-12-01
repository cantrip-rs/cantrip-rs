//! Trusted stdio entry point for a two-seat Manabrew game. Only the seat-tagged
//! recipient messages leave this process. The caller authenticates seats.

mod decision;
mod view;

use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use cantrip_host::protocol::{ActionKindView, PlayerView, ViewHandle, ZoneKindView};
use cantrip_host::session::{Deal, Rejection, SeatVariantSpec, Session};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use decision::{Offer, Reply, Request, Stage, WireAnswer};
use view::{SeatView, player_id};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Setup {
    game_id: String,
    players: [Player; 2],
    seed: u64,
    #[serde(default = "shuffle")]
    shuffle: bool,
    #[serde(default = "minimum_deck_size")]
    minimum_deck_size: u32,
    #[serde(default)]
    starting_life: Option<i32>,
    #[serde(default)]
    chooser: Option<i32>,
}

fn shuffle() -> bool {
    true
}
fn minimum_deck_size() -> u32 {
    60
}

#[derive(Deserialize)]
struct Player {
    name: String,
    deck: Vec<String>,
}

#[derive(Deserialize)]
struct ClientMessage {
    /// Trusted seat routing from the caller, zero based. There is no seat in a Manabrew reply.
    seat: usize,
    message: Value,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Client {
    Response { prompt_id: u32, action: Value },
    Directive { directive: Directive },
    Reconnect,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Directive {
    Concede,
}

#[derive(Serialize)]
struct Recipient {
    seat: usize,
    message: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Step {
    requests: Vec<Request>,
    views: HashMap<String, PlayerView>,
    finished: bool,
    public: Public,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Public {
    view: PlayerView,
    handles: HashMap<String, Vec<(ViewHandle, ViewHandle)>>,
}

struct Game {
    id: String,
    session: Session,
    seats: [SeatView; 2],
    request: Option<Request>,
    stage: Stage,
    live: Option<Offer>,
    prompt_id: u32,
    terminal: bool,
}

impl Game {
    fn new(setup: Setup) -> Result<Self, String> {
        let chooser = match setup.chooser {
            Some(0) => Some(1),
            Some(1) => Some(2),
            Some(_) => return Err("invalid opening chooser".into()),
            None => None,
        };
        let mut session = Session::new(Deal {
            seats: setup
                .players
                .into_iter()
                .map(|p| (p.name, p.deck, Vec::new()))
                .collect(),
            basic_lands_outside: Vec::new(),
            companions: Vec::new(),
            commanders: Vec::new(),
            commander: false,
            minimum_deck_size: setup.minimum_deck_size,
            seed: setup.seed,
            shuffle: setup.shuffle,
            first_player: None,
            chooser,
            variant: vec![
                SeatVariantSpec {
                    starting_life: setup.starting_life,
                    ..Default::default()
                };
                2
            ],
        })
        .map_err(|error| error.detail)?;
        session.show_public();
        let step = session.step();
        let mut game = Game {
            id: setup.game_id,
            session,
            seats: std::array::from_fn(|_| SeatView {
                native: PlayerView::default(),
                public: HashMap::new(),
                public_stack: Default::default(),
            }),
            request: None,
            stage: Stage::Native,
            live: None,
            prompt_id: 0,
            terminal: false,
        };
        game.advance(step)?;
        Ok(game)
    }

    fn advance(&mut self, step: Value) -> Result<(), String> {
        let mut step: Step = serde_json::from_value(step).map_err(|e| e.to_string())?;
        for (i, seat) in self.seats.iter_mut().enumerate() {
            let key = (i + 1).to_string();
            seat.native = step.views.remove(&key).ok_or("missing recipient view")?;
            // A deferred view may still name an object that has tentatively left
            // the stack. Keep its mapping until the seat's snapshot stops naming it.
            seat.public.retain(|handle, _| {
                seat.native
                    .objects
                    .iter()
                    .any(|object| object.handle == *handle)
            });
            seat.public.extend(
                step.public
                    .handles
                    .remove(&key)
                    .ok_or("missing public handle map")?
                    .into_iter()
                    .map(|(public, own)| (own, public)),
            );
            seat.public_stack = step
                .public
                .view
                .zones
                .iter()
                .filter(|zone| zone.kind == Some(ZoneKindView::Stack))
                .flat_map(|zone| zone.contents.iter().copied())
                .collect();
        }
        if step.requests.len() > 1 {
            return Err("multiple native requests cannot share a single Manabrew decision".into());
        }
        self.request = step.requests.pop();
        self.terminal = step.finished;
        self.stage = Stage::Native;
        self.refresh()
    }

    fn refresh(&mut self) -> Result<(), String> {
        self.prompt_id = self
            .prompt_id
            .checked_add(1)
            .ok_or("prompt ID space exhausted")?;
        self.live = self
            .request
            .as_ref()
            .map(|r| {
                decision::offer(
                    r,
                    &self.stage,
                    &self.seats[(r.seat - 1) as usize],
                    self.prompt_id,
                )
            })
            .transpose()?;
        Ok(())
    }

    fn read(&mut self, client: ClientMessage) -> Result<Vec<Recipient>, String> {
        let seat = client.seat;
        if seat >= self.seats.len() {
            return Err("invalid recipient seat".into());
        }
        let prompt_id = client
            .message
            .get("promptId")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok());
        let Ok(message) = serde_json::from_value::<Client>(client.message) else {
            return Ok(vec![reject(
                seat,
                prompt_id,
                "invalidShape",
                "unrecognized message",
            )]);
        };
        match message {
            Client::Reconnect => Ok(self.recipient(seat)),
            Client::Directive {
                directive: Directive::Concede,
            } if self.terminal => Ok(self.recipient(seat)),
            Client::Directive {
                directive: Directive::Concede,
            } => match self.session.concede(seat as i32 + 1) {
                Ok(step) => {
                    self.advance(step)?;
                    Ok(self.broadcast())
                }
                Err(error) => Ok(vec![reject(
                    seat,
                    None,
                    native_error(&error),
                    &error.detail,
                )]),
            },
            Client::Response { prompt_id, action } => self.respond(seat, prompt_id, action),
        }
    }

    fn respond(
        &mut self,
        seat: usize,
        prompt_id: u32,
        action: Value,
    ) -> Result<Vec<Recipient>, String> {
        let error = |code, message: &str| Ok(vec![reject(seat, Some(prompt_id), code, message)]);
        let (Some(request), Some(offer)) = (&self.request, &self.live) else {
            return error("stalePrompt", "no decision is outstanding");
        };
        if prompt_id != self.prompt_id {
            return error("stalePrompt", "this decision has been superseded");
        }
        if request.seat != seat as i32 + 1 {
            return error("wrongPlayer", "this decision belongs to another seat");
        }
        let Ok(answer) = serde_json::from_value::<WireAnswer>(action) else {
            return error("invalidShape", "unrecognized response");
        };
        match decision::answer(request, &self.stage, &self.seats[seat], offer, answer) {
            Ok(Reply::Stage(stage)) => {
                if let Stage::Reorder(eligible) = &stage {
                    let valid = self
                        .session
                        .check(request.request_id, request.seat, eligible)
                        .is_ok_and(|status| status["Complete"] == true);
                    if !valid {
                        return error("invalidShape", "the cards do not satisfy this selection");
                    }
                }
                self.stage = stage;
                self.refresh()?;
                Ok(self.broadcast())
            }
            Ok(Reply::Native(answer)) => {
                match self
                    .session
                    .answer(request.request_id, request.seat, &answer)
                {
                    Ok(step) => {
                        self.advance(step)?;
                        Ok(self.broadcast())
                    }
                    Err(refusal) => error(native_error(&refusal), &refusal.detail),
                }
            }
            Err((code, message)) => error(code, message),
        }
    }

    fn draft(&self, seat: usize) -> Option<Value> {
        let view = &self.seats[seat];
        let request = self
            .request
            .as_ref()
            .filter(|r| r.seat == view.native.viewer)?;
        if let Stage::ActionTargets(action) = &self.stage {
            let option = action.option(request);
            if option.kind == ActionKindView::CastSpell {
                return view.stack_entry(option.source, true);
            }
        }
        None
    }

    fn recipient(&self, seat: usize) -> Vec<Recipient> {
        let deciding = self.request.as_ref().map(|r| r.seat);
        let view = &self.seats[seat];
        let mut messages = vec![Recipient {
            seat,
            message: json!({
                "kind": "state", "state": {"gameView": view.game(&self.id, deciding, self.draft(seat))},
            }),
        }];
        let input = if self.terminal {
            Some(json!({"type": "gameOver"}))
        } else if deciding == Some(view.native.viewer) {
            self.live.as_ref().map(|offer| offer.input.clone())
        } else {
            None
        };
        if let Some(input) = input {
            let mut prompt = json!({
                "promptId": self.prompt_id, "decidingPlayerId": player_id(view.native.viewer), "input": input,
            });
            if let Some(offer) = &self.live
                && !offer.source.is_none()
                && view.object(offer.source).is_some_and(|source| source.known)
            {
                prompt["sourceCard"] = view.card(offer.source);
            }
            messages.push(Recipient {
                seat,
                message: json!({"kind": "prompt", "prompt": prompt}),
            });
        }
        messages
    }

    fn broadcast(&self) -> Vec<Recipient> {
        // Both state messages precede the next prompt so a decision and its observer view
        // always describe the same transition.
        let mut messages: Vec<_> = (0..self.seats.len())
            .flat_map(|seat| self.recipient(seat))
            .collect();
        messages.sort_by_key(|out| out.message["kind"] != "state");
        messages
    }
}

fn native_error(error: &Rejection) -> &'static str {
    match error.code {
        "StaleReply" => "stalePrompt",
        "NotYourTurnToAnswer" => "wrongPlayer",
        _ => "invalidShape",
    }
}

fn reject(seat: usize, prompt_id: Option<u32>, code: &str, message: &str) -> Recipient {
    let mut error = json!({"code": code, "message": message});
    if let Some(prompt_id) = prompt_id {
        error["promptId"] = json!(prompt_id);
    }
    Recipient {
        seat,
        message: json!({"kind": "error", "error": error}),
    }
}

fn write_messages(out: &mut impl Write, messages: &[Recipient]) -> io::Result<()> {
    for message in messages {
        serde_json::to_writer(&mut *out, message)?;
        writeln!(out)?;
    }
    out.flush()
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut lines = io::stdin().lock().lines();
    let mut out = io::stdout().lock();
    let setup = lines.next().transpose()?.ok_or("missing game setup")?;
    let mut game = Game::new(serde_json::from_str(&setup)?)?;
    write_messages(&mut out, &game.broadcast())?;
    for line in lines {
        let message = serde_json::from_str(&line?)?;
        write_messages(&mut out, &game.read(message)?)?;
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("cantrip-manabrew: {error}");
        std::process::exit(1);
    }
}
