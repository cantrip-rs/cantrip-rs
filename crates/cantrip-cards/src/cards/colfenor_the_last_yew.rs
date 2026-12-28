use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Colfenor or another creature you control dies" (CR 700.4, 700.7, 603.10a), about the creature that died.
fn colfenor_or_another_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::this_or_another_creature_you_control_dies(q, me, event)?;
    Fired::about(Target::Object(*old))
}

/// "Other target creature card with lesser toughness from your graveyard" (CR 115.1, 608.2h): not the card the dead creature
/// became ("other"), and of toughness less than that creature had as it last was on the battlefield.
fn other_creature_card_with_lesser_toughness(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!((t, q.event_subject()), (Target::Object(card), Target::Object(died))
            if !q.found_all_after_move(died).contains(&card)
                && q.chars(card).toughness.zip(q.chars(died).toughness).is_some_and(|(theirs, its)| theirs < its))
}

// Reach and vigilance are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, colfenor_or_another_creature_you_control_dies),
        effects::return_first_target_to_hand,
        "Whenever Colfenor or another creature you control dies, return up to one other target creature card with lesser toughness from your graveyard to your hand.",
    )
    .targets(&[target(other_creature_card_with_lesser_toughness).optional()])],
    ..oracle::COLFENOR_THE_LAST_YEW
};
