//! Project an already-redacted native seat view into the Manabrew decision profile.

use std::collections::{HashMap, HashSet};

use cantrip_host::protocol::*;
use serde_json::{Value, json};

pub fn player_id(seat: i32) -> String {
    if seat > 0 {
        format!("player-{}", seat - 1)
    } else {
        String::new()
    }
}

pub fn mana_symbol(mana: ManaTypeView) -> &'static str {
    match mana {
        ManaTypeView::White => "W",
        ManaTypeView::Blue => "U",
        ManaTypeView::Black => "B",
        ManaTypeView::Red => "R",
        ManaTypeView::Green => "G",
        ManaTypeView::Colorless => "C",
    }
}

pub const MANA: [ManaTypeView; 6] = [
    ManaTypeView::White,
    ManaTypeView::Blue,
    ManaTypeView::Black,
    ManaTypeView::Red,
    ManaTypeView::Green,
    ManaTypeView::Colorless,
];

pub fn color_symbol(color: ColorView) -> &'static str {
    match color {
        ColorView::White => "W",
        ColorView::Blue => "U",
        ColorView::Black => "B",
        ColorView::Red => "R",
        ColorView::Green => "G",
    }
}

pub struct SeatView {
    pub native: PlayerView,
    /// Public handles are shared across seats. Private handles are scoped to this seat.
    pub public: HashMap<ViewHandle, ViewHandle>,
    pub public_stack: HashSet<ViewHandle>,
}

impl SeatView {
    pub fn object(&self, handle: ViewHandle) -> Option<&ObjectView> {
        let index = self
            .native
            .objects
            .binary_search_by_key(&handle, |card| card.handle)
            .ok()?;
        Some(&self.native.objects[index])
    }

    pub fn id(&self, handle: ViewHandle) -> String {
        match self.public.get(&handle) {
            Some(id) => format!("public-{}", id.0),
            None => format!("seat-{}-{}", self.native.viewer, handle.0),
        }
    }

    pub fn target(&self, target: &TargetMessage) -> Value {
        if target.player > 0 {
            json!({"kind": "player", "id": player_id(target.player)})
        } else {
            let spell = self
                .object(target.object)
                .is_some_and(|object| object.zone == Some(ZoneKindView::Stack));
            json!({"kind": if spell { "spell" } else { "card" }, "id": self.id(target.object)})
        }
    }

    pub fn card(&self, handle: ViewHandle) -> Value {
        let id = self.id(handle);
        let Some(card) = self.object(handle).filter(|card| card.known) else {
            return json!({"id": id, "visibility": "hidden"});
        };
        json!({
            "id": id, "visibility": "visible",
            "identity": {"name": card.name, "isToken": card.kind == ObjectKindView::Token},
            "color": card.colors.iter().map(|&c| color_symbol(c)).collect::<String>(),
            "controllerId": player_id(card.controller), "ownerId": player_id(card.owner),
            "manaCost": card.mana_cost, "cmc": card.mana_value, "text": card.oracle_text,
            "types": card.card_types, "subtypes": card.subtypes, "supertypes": card.supertypes,
            "power": card.power.map(|n| n.to_string()), "toughness": card.toughness.map(|n| n.to_string()),
            "tapped": card.tapped, "summoningSick": card.summoning_sick, "damage": card.damage_marked,
            "isFaceDown": card.face_down,
            "counters": card.counters.iter().map(|c| (&c.name, c.count.max(0))).collect::<HashMap<_, _>>(),
            "attachedTo": (!card.attached_to.is_none()).then(|| self.id(card.attached_to)),
        })
    }

    pub fn stack_entry(&self, handle: ViewHandle, is_casting: bool) -> Option<Value> {
        let object = self.object(handle)?;
        let targets = object
            .targets
            .iter()
            .map(|t| {
                self.target(&TargetMessage {
                    player: t.player,
                    object: t.object,
                })
            })
            .collect::<Vec<_>>();
        let id = self.id(handle);
        let mut entry = json!({
            "id": id, "sourceId": id, "controllerId": player_id(object.controller), "ownerId": player_id(object.owner),
            "sourceCard": self.card(handle), "text": object.oracle_text, "targets": targets,
            "isCasting": is_casting,
            "isPermanentSpell": object.kind != ObjectKindView::AbilityOnStack
                && !object.card_types.iter().any(|kind| matches!(kind, CardTypeView::Instant | CardTypeView::Sorcery)),
        });
        if !object.announced_mode_indices.is_empty() {
            entry["announcedModes"] = json!(
                object
                    .announced_mode_indices
                    .iter()
                    .map(|i| i + 1)
                    .collect::<Vec<_>>()
            );
        }
        Some(entry)
    }

    pub fn zone(&self, kind: ZoneKindView, seat: i32) -> &[ViewHandle] {
        self.native
            .zones
            .iter()
            .find(|z| z.kind == Some(kind) && z.owner == seat)
            .map_or(&[], |z| z.contents.as_slice())
    }

    pub fn game(&self, game_id: &str, choosing: Option<i32>, draft: Option<Value>) -> Value {
        let mut zones = Vec::new();
        let mut stack = Vec::new();
        for zone in &self.native.zones {
            let Some(kind) = zone.kind else { continue };
            if kind == ZoneKindView::Stack {
                for &handle in &zone.contents {
                    // Cantrip puts a spell on its internal stack during CR 601.2.
                    // The public snapshot identifies the spells it has published.
                    let is_casting = !self
                        .public
                        .get(&handle)
                        .is_some_and(|h| self.public_stack.contains(h));
                    if (!is_casting || choosing == Some(self.native.viewer))
                        && let Some(entry) = self.stack_entry(handle, is_casting)
                    {
                        stack.push(entry);
                    }
                }
                continue;
            }
            let name = zone_name(kind);
            if matches!(kind, ZoneKindView::Battlefield | ZoneKindView::Exile) {
                for player in &self.native.players {
                    let handles = zone.contents.iter().copied().filter(|&handle| {
                        self.object(handle).is_some_and(|object| {
                            let owner = if kind == ZoneKindView::Battlefield {
                                object.controller
                            } else {
                                object.owner
                            };
                            owner == player.seat
                        })
                    });
                    let cards: Vec<_> = handles.map(|h| self.card(h)).collect();
                    zones.push(json!({"zone": name, "ownerId": player_id(player.seat), "count": cards.len(), "cards": cards}));
                }
            } else {
                let cards: Vec<_> = zone
                    .contents
                    .iter()
                    .map(|&handle| self.card(handle))
                    .collect();
                zones.push(json!({"zone": name, "ownerId": player_id(zone.owner), "count": zone.count.max(0), "cards": cards}));
            }
        }
        stack.extend(draft);
        let players: Vec<_> = self.native.players.iter().map(|p| {
            let mana = MANA.iter().zip(p.mana).filter(|(_, amount)| *amount > 0)
                .map(|(&mana, amount)| (mana_symbol(mana), amount)).collect::<HashMap<_, _>>();
            json!({
                "id": player_id(p.seat), "name": p.name, "life": p.life, "isHuman": true,
                "status": match p.status {
                    PlayerStatusView::Active => "playing", PlayerStatusView::Lost => "lost",
                    PlayerStatusView::Conceded => "conceded",
                },
                "landsPlayedThisTurn": p.lands_played_this_turn, "teamNumber": p.team,
                "controlledBy": (p.controlled_by > 0).then(|| player_id(p.controlled_by)),
                "manaPool": mana, "hasCityBlessing": p.has_citys_blessing, "hasEnduringStory": p.has_enduring_story,
                "ringLevel": 0, "speed": p.speed.unwrap_or_default(), "commanderDamage": {},
                "counters": {"poison": p.poison_counters.max(0), "energy": p.energy.max(0)},
            })
        }).collect();
        let blocks: Vec<_> = self
            .native
            .combat
            .blocks
            .iter()
            .flat_map(|row| {
                row.blockers
                    .iter()
                    .map(|&h| json!({"attackerId": self.id(row.attacker), "blockerId": self.id(h)}))
            })
            .collect();
        let game_over = self.native.outcome != GameOutcomeView::InProgress;
        let mut view = json!({
            "gameId": game_id, "turn": self.native.turn.max(0), "step": step_name(self.native.step),
            "players": players, "zones": zones, "stack": stack, "combatAssignments": blocks,
            "activePlayerId": player_id(self.native.active_player), "priorityPlayerId": player_id(self.native.priority_player),
            "gameOver": game_over, "winnerId": (self.native.winning_team > 0).then(|| player_id(self.native.winning_team)),
            "monarchId": self.native.players.iter().find(|p| p.is_monarch).map(|p| player_id(p.seat)),
            "initiativeHolderId": self.native.players.iter().find(|p| p.has_initiative).map(|p| player_id(p.seat)),
            "dayTime": match self.native.day_night {
                DayNightView::Neither => "neither", DayNightView::Day => "day", DayNightView::Night => "night",
            },
        });
        if let Some(seat) = choosing.filter(|_| !game_over) {
            if seat == self.native.viewer {
                view["decidingPlayerId"] = json!(player_id(seat));
            } else {
                view["decisionStatus"] =
                    json!({"kind": "waiting", "decidingPlayerId": player_id(seat)});
            }
        }
        view
    }
}

fn zone_name(kind: ZoneKindView) -> &'static str {
    match kind {
        ZoneKindView::Battlefield => "battlefield",
        ZoneKindView::Hand => "hand",
        ZoneKindView::Library => "library",
        ZoneKindView::Graveyard => "graveyard",
        ZoneKindView::Exile => "exile",
        ZoneKindView::Command => "command",
        ZoneKindView::Sideboard => "sideboard",
        ZoneKindView::Stack | ZoneKindView::Gone => unreachable!("not a Manabrew zone"),
    }
}

fn step_name(step: Option<TurnStepView>) -> &'static str {
    match step.unwrap_or(TurnStepView::Untap) {
        TurnStepView::Untap => "untap",
        TurnStepView::Upkeep => "upkeep",
        TurnStepView::Draw => "draw",
        TurnStepView::PrecombatMain => "main1",
        TurnStepView::BeginCombat => "combatBegin",
        TurnStepView::DeclareAttackers => "combatDeclareAttackers",
        TurnStepView::DeclareBlockers => "combatDeclareBlockers",
        TurnStepView::CombatDamage => "combatDamage",
        TurnStepView::EndOfCombat => "combatEnd",
        TurnStepView::PostcombatMain => "main2",
        TurnStepView::End => "endOfTurn",
        TurnStepView::Cleanup => "cleanup",
    }
}
