use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature dies or another artifact you control is put into a graveyard from the battlefield" (CR 700.4, 603.10a,
/// 700.7): each looked back on as it last was, this permanent among them, so artifacts leaving together each trigger it. The
/// ability is about that permanent, whose mana value bounds the target (the ruling).
fn this_or_another_artifact_you_control_is_put_into_a_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, old| {
        q.chars(old).is(CardType::Artifact) && q.controller(old) == me.controller
    })?;
    Fired::about(Target::Object(old))
}

/// "Target artifact card in your graveyard with lesser mana value" (CR 115.1, 202.3): lesser than the mana value of the permanent
/// that was put there, as it last was on the battlefield (X is 0 there, CR 107.3).
fn artifact_card_with_lesser_mana_value(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    match (t, q.event_subject()) {
        (Target::Object(card), Target::Object(left)) => {
            targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact]) && q.mana_value(card) < q.mana_value(left)
        }
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_artifact_you_control_is_put_into_a_graveyard),
        effects::return_first_target_to_hand,
        "Whenever this creature dies or another artifact you control is put into a graveyard from the battlefield, return to your hand target artifact card in your graveyard with lesser mana value.",
    )
    .targets(&[target(artifact_card_with_lesser_mana_value)])],
    ..oracle::SCRAP_TRAWLER
};
