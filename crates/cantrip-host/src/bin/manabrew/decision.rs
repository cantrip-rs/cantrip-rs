//! Manabrew decision shapes and the native answers that implement them.

use cantrip_host::protocol::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::view::{SeatView, color_symbol, mana_symbol, player_id};

pub type Refusal = (&'static str, &'static str);

const INVALID: Refusal = ("invalidShape", "answer does not match the offered choice");
const CANCEL: Refusal = ("cancelNotAllowed", "this decision cannot be canceled");

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Request {
    pub request_id: u32,
    pub seat: i32,
    pub for_seat: i32,
    pub may_cancel: bool,
    pub prompt: PromptPayload,
}

/// Extra wire decisions completed while the native request is still outstanding.
#[derive(Default)]
pub enum Stage {
    #[default]
    Native,
    ActionTargets(Action),
    Reorder(Vec<ViewHandle>),
}

pub enum Reply {
    Native(AnswerPayload),
    Stage(Stage),
}

#[derive(Clone, Copy)]
pub struct Action {
    index: usize,
    color: Option<ColorView>,
}

impl Action {
    pub fn option<'a>(&self, request: &'a Request) -> &'a ActionOptionMessage {
        let options = match &request.prompt {
            PromptPayload::PriorityPromptMessage(p) => &p.options,
            PromptPayload::PayCostsPromptMessage(p) => &p.options,
            _ => unreachable!("offered action belongs to an action prompt"),
        };
        &options[self.index]
    }

    fn answer(&self, request: &Request, targets: Vec<TargetMessage>) -> AnswerPayload {
        let mut answer = TakeActionAnswer::take(self.option(request));
        answer.color = self.color;
        answer.targets = targets;
        AnswerPayload::TakeActionAnswer(answer)
    }
}

pub struct Offer {
    pub input: Value,
    pub source: ViewHandle,
    actions: Vec<Action>,
}

impl Offer {
    fn plain(input: Value, source: ViewHandle) -> Self {
        Self {
            input,
            source,
            actions: Vec::new(),
        }
    }
}

pub fn offer(
    req: &Request,
    stage: &Stage,
    view: &SeatView,
    prompt_id: u32,
) -> Result<Offer, String> {
    if let Stage::ActionTargets(action) = stage {
        let option = action.option(req);
        let min = if option.targets_optional {
            0
        } else {
            option.targets_required
        };
        return Ok(Offer::plain(
            target_input(
                view,
                &option.target_candidates,
                min,
                option.targets_required,
                true,
            ),
            option.source,
        ));
    }
    if let Stage::Reorder(cards) = stage {
        let items: Vec<_> = cards
            .iter()
            .map(|&h| json!({"id": view.id(h), "card": view.card(h)}))
            .collect();
        return Ok(Offer::plain(
            json!({
                "type": "reorder", "presentation": {"title": "Order the cards from top to bottom"}, "items": items,
            }),
            source(req),
        ));
    }
    use PromptPayload as P;
    let input = match &req.prompt {
        P::ChooseStartingPlayerPromptMessage(p) => {
            json!({"type": "chooseStartingPlayer", "playerIds": p.candidates.iter().map(|&p| player_id(p)).collect::<Vec<_>>()})
        }
        P::MulliganPromptMessage(p) => json!({
            "type": "mulligan", "mulliganCount": p.mulligans,
            "handCardIds": ids(view, view.zone(ZoneKindView::Hand, req.for_seat)),
        }),
        P::ChooseCardsPromptMessage(p)
            if p.purpose == CardChoicePurposeView::PutOnBottom && view.native.turn == 0 =>
        {
            json!({
                "type": "mulliganPutBack", "handCardIds": ids(view, &p.cards),
                "cards": cards(view, &p.cards), "count": p.count,
            })
        }
        P::ChooseCardsPromptMessage(p) => {
            let (min, max) = card_bounds(p);
            json!({"type": "chooseCards", "presentation": {"title": format!("{:?}", p.purpose)},
                "cards": cards(view, &p.cards), "min": min, "max": max})
        }
        P::DiscardPromptMessage(p) => json!({
            "type": "chooseCards", "presentation": {"title": "Discard to hand size"},
            "cards": cards(view, &p.hand), "min": p.count, "max": p.count,
        }),
        P::PriorityPromptMessage(p) => return Ok(action_offer(view, &p.options, None, prompt_id)),
        P::PayCostsPromptMessage(p) if p.announces_x_or_kicks => json!({
            "type": "chooseNumber", "presentation": {"title": "Announce a number"},
            "min": p.least_announced, "max": p.most_announced,
        }),
        P::PayCostsPromptMessage(p) => {
            return Ok(action_offer(view, &p.options, Some(p), prompt_id));
        }
        P::ChooseTargetPromptMessage(p) => {
            let min = if p.optional {
                p.minimum
            } else {
                p.minimum.max(p.count)
            };
            let max = if p.any_number {
                p.candidates.len() as i32
            } else {
                p.count
            };
            target_input(view, &p.candidates, min, max, req.may_cancel)
        }
        P::ChooseModesPromptMessage(p) => {
            let options: Vec<_> = p
                .eligible
                .iter()
                .map(|&i| {
                    json!({
                        "label": p.modes[i as usize], "canRepeat": p.may_repeat,
                        "weight": p.pawprints.get(i as usize).copied().unwrap_or(1),
                    })
                })
                .collect();
            json!({
                "type": "chooseFromSelection", "presentation": {"title": p.heading, "description": p.detail},
                "options": options, "minTotal": p.count, "maxTotal": p.at_most.max(p.count),
                "modeIds": p.eligible.iter().map(|i| i + 1).collect::<Vec<_>>(),
            })
        }
        P::MayPromptMessage(p) => {
            let mut input = json!({
                "type": "chooseBoolean", "presentation": {"title": p.question, "description": p.event, "text": p.detail},
                "confirmLabel": if p.yes.is_empty() {"Yes"} else {&p.yes},
                "denyLabel": if p.no.is_empty() {"No"} else {&p.no},
            });
            if let Some(damage) = &p.damage
                && view.object(damage.source).is_some()
            {
                input["damageReplacement"] = json!({
                    "source": view.target(&TargetMessage::object(damage.source)),
                    "affected": view.target(&damage.affected), "amount": damage.amount,
                });
            }
            input
        }
        P::ChooseColorsPromptMessage(p) => json!({
            "type": "chooseColor", "presentation": {"title": p.verb}, "amount": p.count, "repeatAllowed": p.may_repeat,
            "validColors": p.choices.iter().map(|&c| color_symbol(c)).collect::<Vec<_>>(),
        }),
        P::ChooseNumberPromptMessage(p) => json!({
            "type": "chooseNumber", "presentation": {"title": "Choose a number"},
            "min": p.least, "max": p.most,
        }),
        P::DeclareAttackersPromptMessage(p) => attackers(view, p),
        P::DeclareBlockersPromptMessage(p) => blockers(view, p),
        other => {
            return Err(format!(
                "Manabrew decision profile cannot express {}",
                other.kind_name()
            ));
        }
    };
    Ok(Offer::plain(input, source(req)))
}

fn source(req: &Request) -> ViewHandle {
    use PromptPayload as P;
    match &req.prompt {
        P::ChooseCardsPromptMessage(p) => p.source,
        P::ChooseTargetPromptMessage(p) => p.source,
        P::ChooseModesPromptMessage(p) => p.source,
        P::ChooseColorsPromptMessage(p) => p.source,
        P::ChooseNumberPromptMessage(p) => p.source,
        P::MayPromptMessage(p) => p.source,
        P::PayCostsPromptMessage(p) => p.spell,
        _ => ViewHandle::NONE,
    }
}

fn ids(view: &SeatView, handles: &[ViewHandle]) -> Vec<String> {
    handles.iter().map(|&h| view.id(h)).collect()
}

fn cards(view: &SeatView, handles: &[ViewHandle]) -> Vec<Value> {
    handles.iter().map(|&h| view.card(h)).collect()
}

fn card_bounds(p: &ChooseCardsPrompt) -> (i32, i32) {
    match p.count_kind {
        CountKindView::Exactly | CountKindView::AsManyAsCan => (p.count, p.count),
        CountKindView::UpTo => (p.minimum, p.count),
        CountKindView::AnyNumber => (p.minimum, p.cards.len() as i32),
    }
}

fn target_input(
    view: &SeatView,
    targets: &[TargetMessage],
    min: i32,
    max: i32,
    cancel: bool,
) -> Value {
    json!({
        "type": "chooseBoardTargets", "presentation": {"title": "Choose targets"},
        "candidates": targets.iter().map(|t| view.target(t)).collect::<Vec<_>>(),
        "minTargets": min, "maxTargets": max, "chosenTargets": 0, "cancellable": cancel,
        "hostile": false, "intent": "friendly",
    })
}

fn attackers(view: &SeatView, p: &DeclareAttackersPrompt) -> Value {
    let mut targets = Vec::new();
    for &seat in &p.attackable_players {
        let label = view
            .native
            .players
            .iter()
            .find(|p| p.seat == seat)
            .map(|p| &p.name);
        targets.push(json!({"id": player_id(seat), "label": label, "kind": "player"}));
    }
    for (kind, objects) in [
        ("planeswalker", &p.attackable_planeswalkers),
        ("battle", &p.attackable_battles),
    ] {
        targets.extend(objects.iter().map(
            |&h| json!({"id": view.id(h), "label": view.object(h).map(|p| &p.name), "kind": kind}),
        ));
    }
    let attackers: Vec<_> = p.eligible.iter().map(|&h| {
        let legal: Vec<_> = p.attacks_for(h).iter().map(|a| attack_target(view, a)).collect();
        json!({
            "attackerId": view.id(h), "validTargetIds": legal,
            "mustAttack": p.requirements.iter().any(|r| r.attacker == h),
            "suggestedTargetId": p.suggested.iter().find(|a| a.attacker == h).map(|a| attack_target(view, a)),
        })
    }).collect();
    json!({"type": "chooseAttackers", "attackers": attackers, "attackTargets": targets})
}

fn attack_target(view: &SeatView, a: &AttackMessage) -> String {
    if a.target_player > 0 {
        player_id(a.target_player)
    } else {
        view.id(a.target_permanent)
    }
}

fn blockers(view: &SeatView, p: &DeclareBlockersPrompt) -> Value {
    let attackers: Vec<_> = p.attackers.iter().enumerate().map(|(i, &attacker)| {
        let candidates: Vec<_> = p.allowed.iter().filter(|b| b.attacker == attacker).map(|b| view.id(b.blocker)).collect();
        json!({
            "attackerId": view.id(attacker), "validBlockerIds": candidates,
            "minBlockers": p.minimum_blockers.get(i).copied().unwrap_or(1),
            "maxBlockers": p.maximum_blockers.get(i).filter(|&&n| n > 0),
            "mustBeBlocked": p.requirements.iter().any(|r| r.attacker == attacker && r.blocker.is_none()),
        })
    }).collect();
    json!({"type": "chooseBlockers", "attackers": attackers, "availableBlockerIds": ids(view, &p.eligible)})
}

fn action_offer(
    view: &SeatView,
    native: &[ActionOptionMessage],
    payment: Option<&PayCostsPrompt>,
    prompt_id: u32,
) -> Offer {
    use ActionKindView as K;
    let mut actions = Vec::new();
    let mut shown = Vec::new();
    for (index, option) in native.iter().enumerate() {
        let card_id = view.id(option.source);
        let mut add = |mut entry: Value, color| {
            entry["id"] = json!(format!("{prompt_id}-{}", actions.len()));
            shown.push(entry);
            actions.push(Action { index, color });
        };
        match option.kind {
            K::PlayLand | K::CastSpell if payment.is_none() => add(
                json!({
                    "type": "cast", "cardId": card_id, "mode": {"type": if option.alternative > 0 || option.without_paying_mana_cost {
                        "staticAlternative"
                    } else {
                        "normal"
                    }}, "label": option.spell_name,
                }),
                None,
            ),
            K::UndoManaAbility => add(json!({"type": "undoMana", "cardId": card_id}), None),
            K::ActivateAbility => {
                let mana_ability = !option.produces.is_empty()
                    || !option.produces_alternatives.is_empty()
                    || option.produces_of_any_one_color > 0
                    || option.produces_of_any_color_each > 0;
                if payment.is_some() && !mana_ability {
                    continue;
                }
                let kind = if payment.is_some() {
                    "activateManaAbility"
                } else {
                    "activateAbility"
                };
                let entry = json!({
                    "type": kind, "cardId": card_id, "description": option.description, "abilityIndex": option.ability_index,
                    "isManaAbility": mana_ability, "cost": option.cost_text,
                });
                if option.produces_of_any_one_color > 0 && !option.color_choices.is_empty() {
                    for &color in &option.color_choices {
                        let mut choice = entry.clone();
                        choice["producedMana"] = json!([{"color": color_symbol(color), "amount": option.produces_of_any_one_color}]);
                        add(choice, Some(color));
                    }
                } else if option.color_choices.is_empty() {
                    let mut choice = entry;
                    if !option.produces.is_empty() {
                        let mut mana = std::collections::BTreeMap::new();
                        for &color in &option.produces {
                            *mana.entry(mana_symbol(color)).or_insert(0) += 1;
                        }
                        choice["producedMana"] = json!(
                            mana.into_iter()
                                .map(|(color, amount)| {
                                    json!({"color": color, "amount": amount})
                                })
                                .collect::<Vec<_>>()
                        );
                    }
                    add(choice, None);
                }
            }
            _ => {}
        }
    }
    let (input, source) = if let Some(p) = payment {
        let card_name = view
            .object(p.spell)
            .filter(|o| o.known)
            .map_or("", |o| o.name.as_str());
        (
            json!({
                "type": "payManaCost", "presentation": {"title": "Pay mana cost"}, "actions": shown,
                "cardId": view.id(p.spell), "cardName": card_name, "manaCost": p.remaining,
                "cancellable": native.iter().any(|o| o.kind == K::CancelCasting),
                "canConfirmFromPool": native.iter().any(|o| matches!(o.kind, K::PayCost | K::ConfirmCasting)),
            }),
            p.spell,
        )
    } else {
        (
            json!({"type": "chooseAction", "actions": shown}),
            ViewHandle::NONE,
        )
    };
    Offer {
        input,
        source,
        actions,
    }
}

#[derive(Deserialize)]
pub struct WireAnswer {
    #[serde(rename = "type")]
    pub kind: String,
    pub output: Output,
}

#[derive(Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Output {
    Pass {
        #[serde(default)]
        until: Option<Value>,
        #[serde(default)]
        exhaust_stack: bool,
    },
    Act {
        action_id: String,
    },
    Cancel,
    Pay,
    ChooseStartingPlayerDecision {
        player_id: String,
    },
    MulliganDecision {
        keep: bool,
    },
    MulliganPutBackDecision {
        card_ids: Vec<String>,
    },
    BoardTargets {
        chosen: Vec<WireTarget>,
    },
    ChooseCardsDecision {
        chosen_card_ids: Vec<String>,
    },
    ReorderDecision {
        ordered_ids: Vec<String>,
    },
    SelectionDecision {
        chosen_indices: Vec<usize>,
    },
    Decision {
        value: bool,
    },
    ColorDecision {
        chosen_colors: std::collections::BTreeMap<String, u32>,
    },
    NumberDecision {
        chosen_number: Option<i32>,
    },
    DeclareAttackers {
        assignments: Vec<Attack>,
    },
    DeclareBlockers {
        assignments: Vec<Block>,
    },
}

#[derive(Deserialize)]
pub struct WireTarget {
    kind: String,
    id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attack {
    attacker_id: String,
    target_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Block {
    attacker_id: String,
    blocker_id: String,
}

pub fn answer(
    req: &Request,
    stage: &Stage,
    view: &SeatView,
    offer: &Offer,
    wire: WireAnswer,
) -> Result<Reply, Refusal> {
    let kind = offer.input["type"].as_str().expect("offers are typed");
    if kind != wire.kind {
        return Err(("wrongPromptType", "wrong response type for this prompt"));
    }
    use Output as O;
    use PromptPayload as P;
    let native = match (kind, &req.prompt, stage, wire.output) {
        (
            "chooseAction",
            P::PriorityPromptMessage(_),
            _,
            O::Pass {
                until: None,
                exhaust_stack: false,
            },
        ) => AnswerPayload::PassAnswer(PassAnswer {}),
        ("chooseAction" | "payManaCost", _, _, O::Act { action_id }) => {
            let actions = offer.input["actions"].as_array().expect("action offer");
            let i = actions
                .iter()
                .position(|entry| entry["id"] == action_id)
                .ok_or(("unknownActionId", "action is not in this offer"))?;
            let action = offer.actions[i];
            if action.option(req).targets_required > 0 {
                return Ok(Reply::Stage(Stage::ActionTargets(action)));
            }
            action.answer(req, Vec::new())
        }
        ("chooseBoardTargets", _, Stage::ActionTargets(_), O::Cancel) => {
            return Ok(Reply::Stage(Stage::Native));
        }
        ("chooseBoardTargets" | "payManaCost", _, _, O::Cancel) => {
            if offer.input["cancellable"] != true {
                return Err(CANCEL);
            }
            if let P::PayCostsPromptMessage(p) = &req.prompt {
                let option = p
                    .options
                    .iter()
                    .find(|o| o.kind == ActionKindView::CancelCasting)
                    .ok_or(CANCEL)?;
                AnswerPayload::TakeActionAnswer(TakeActionAnswer::take(option))
            } else {
                AnswerPayload::CancelAnnouncementAnswer(CancelAnnouncementAnswer {})
            }
        }
        ("chooseBoardTargets", _, Stage::ActionTargets(action), O::BoardTargets { chosen }) => {
            let targets = selected_targets(
                view,
                &action.option(req).target_candidates,
                &offer.input,
                &chosen,
            )?;
            action.answer(req, targets)
        }
        ("chooseBoardTargets", P::ChooseTargetPromptMessage(p), _, O::BoardTargets { chosen }) => {
            AnswerPayload::TargetsChosenAnswer(TargetsChosenAnswer {
                targets: selected_targets(view, &p.candidates, &offer.input, &chosen)?,
            })
        }
        ("payManaCost", P::PayCostsPromptMessage(p), _, O::Pay) => {
            let option = p
                .options
                .iter()
                .find(|o| {
                    matches!(
                        o.kind,
                        ActionKindView::ConfirmCasting | ActionKindView::PayCost
                    )
                })
                .ok_or(INVALID)?;
            AnswerPayload::TakeActionAnswer(TakeActionAnswer::take(option))
        }
        (
            "chooseStartingPlayer",
            P::ChooseStartingPlayerPromptMessage(p),
            _,
            O::ChooseStartingPlayerDecision { player_id: id },
        ) => {
            let player = p
                .candidates
                .iter()
                .copied()
                .find(|&p| player_id(p) == id)
                .ok_or(INVALID)?;
            AnswerPayload::PlayerChosenAnswer(PlayerChosenAnswer { player })
        }
        ("mulligan", _, _, O::MulliganDecision { keep }) => {
            AnswerPayload::MayChosenAnswer(MayChosenAnswer { accept: !keep })
        }
        (
            "mulliganPutBack",
            P::ChooseCardsPromptMessage(p),
            _,
            O::MulliganPutBackDecision { card_ids },
        ) => selected_cards(view, &p.cards, &card_ids)?,
        (
            "chooseCards",
            P::ChooseCardsPromptMessage(p),
            _,
            O::ChooseCardsDecision { chosen_card_ids },
        ) => {
            let selected = card_handles(view, &p.cards, &chosen_card_ids)?;
            if p.last_chosen_on_top && selected.len() > 1 {
                let (min, max) = card_bounds(p);
                if !(min..=max).contains(&(selected.len() as i32)) {
                    return Err(INVALID);
                }
                return Ok(Reply::Stage(Stage::Reorder(selected)));
            }
            AnswerPayload::CardsChosenAnswer(CardsChosenAnswer { cards: selected })
        }
        (
            "chooseCards",
            P::DiscardPromptMessage(p),
            _,
            O::ChooseCardsDecision { chosen_card_ids },
        ) => selected_cards(view, &p.hand, &chosen_card_ids)?,
        ("reorder", _, Stage::Reorder(eligible), O::ReorderDecision { ordered_ids }) => {
            let mut order = card_handles(view, eligible, &ordered_ids)?;
            if order.len() != eligible.len() {
                return Err(INVALID);
            }
            // This stage is only opened for a native question marked LastChosenOnTop.
            order.reverse();
            AnswerPayload::CardsChosenAnswer(CardsChosenAnswer { cards: order })
        }
        (
            "chooseFromSelection",
            P::ChooseModesPromptMessage(p),
            _,
            O::SelectionDecision { chosen_indices },
        ) => {
            let modes = chosen_indices
                .into_iter()
                .map(|i| p.eligible.get(i).copied().ok_or(INVALID))
                .collect::<Result<_, _>>()?;
            AnswerPayload::ModesChosenAnswer(ModesChosenAnswer { modes })
        }
        ("chooseBoolean", _, _, O::Decision { value }) => {
            AnswerPayload::MayChosenAnswer(MayChosenAnswer { accept: value })
        }
        ("chooseColor", P::ChooseColorsPromptMessage(p), _, O::ColorDecision { chosen_colors }) => {
            let mut colors = Vec::new();
            for (symbol, count) in chosen_colors {
                if count > p.count as u32 || count > 1 && !p.may_repeat {
                    return Err(INVALID);
                }
                let color = p
                    .choices
                    .iter()
                    .copied()
                    .find(|&c| color_symbol(c) == symbol)
                    .ok_or(INVALID)?;
                colors.extend(std::iter::repeat_n(color, count as usize));
            }
            if colors.len() as i32 != p.count {
                return Err(INVALID);
            }
            AnswerPayload::ColorsChosenAnswer(ColorsChosenAnswer { colors })
        }
        (
            "chooseNumber",
            P::PayCostsPromptMessage(_),
            _,
            O::NumberDecision {
                chosen_number: Some(value),
            },
        ) => AnswerPayload::AnnounceAnswer(AnnounceAnswer { value }),
        (
            "chooseNumber",
            P::ChooseNumberPromptMessage(_),
            _,
            O::NumberDecision {
                chosen_number: Some(value),
            },
        ) => AnswerPayload::NumberChosenAnswer(NumberChosenAnswer {
            value: u32::try_from(value).map_err(|_| INVALID)?,
        }),
        (
            "chooseAttackers",
            P::DeclareAttackersPromptMessage(p),
            _,
            O::DeclareAttackers { assignments },
        ) => {
            let attacks = assignments
                .iter()
                .map(|a| {
                    let h = p
                        .eligible
                        .iter()
                        .copied()
                        .find(|&h| view.id(h) == a.attacker_id)
                        .ok_or(INVALID)?;
                    p.attacks_for(h)
                        .into_iter()
                        .find(|target| attack_target(view, target) == a.target_id)
                        .ok_or(INVALID)
                })
                .collect::<Result<_, _>>()?;
            AnswerPayload::AttackersDeclaredAnswer(AttackersDeclaredAnswer { attacks })
        }
        (
            "chooseBlockers",
            P::DeclareBlockersPromptMessage(p),
            _,
            O::DeclareBlockers { assignments },
        ) => {
            let blocks = assignments
                .iter()
                .map(|a| {
                    p.allowed
                        .iter()
                        .find(|b| {
                            view.id(b.attacker) == a.attacker_id
                                && view.id(b.blocker) == a.blocker_id
                        })
                        .cloned()
                        .ok_or(INVALID)
                })
                .collect::<Result<_, _>>()?;
            AnswerPayload::BlockersDeclaredAnswer(BlockersDeclaredAnswer { blocks })
        }
        _ => return Err(INVALID),
    };
    Ok(Reply::Native(native))
}

fn selected_targets(
    view: &SeatView,
    eligible: &[TargetMessage],
    input: &Value,
    chosen: &[WireTarget],
) -> Result<Vec<TargetMessage>, Refusal> {
    let range =
        input["minTargets"].as_i64().unwrap_or(0)..=input["maxTargets"].as_i64().unwrap_or(0);
    if !range.contains(&(chosen.len() as i64)) {
        return Err(INVALID);
    }
    let mut selected = Vec::new();
    for wire in chosen {
        let target = eligible
            .iter()
            .find(|candidate| {
                let item = view.target(candidate);
                item["kind"] == wire.kind && item["id"] == wire.id
            })
            .ok_or(INVALID)?;
        if selected.contains(target) {
            return Err(INVALID);
        }
        selected.push(target.clone());
    }
    Ok(selected)
}

fn card_handles(
    view: &SeatView,
    eligible: &[ViewHandle],
    ids: &[String],
) -> Result<Vec<ViewHandle>, Refusal> {
    let mut selected = Vec::new();
    for id in ids {
        let handle = eligible
            .iter()
            .copied()
            .find(|&h| view.id(h) == *id)
            .ok_or(INVALID)?;
        if selected.contains(&handle) {
            return Err(INVALID);
        }
        selected.push(handle);
    }
    Ok(selected)
}

fn selected_cards(
    view: &SeatView,
    eligible: &[ViewHandle],
    ids: &[String],
) -> Result<AnswerPayload, Refusal> {
    Ok(AnswerPayload::CardsChosenAnswer(CardsChosenAnswer {
        cards: card_handles(view, eligible, ids)?,
    }))
}
