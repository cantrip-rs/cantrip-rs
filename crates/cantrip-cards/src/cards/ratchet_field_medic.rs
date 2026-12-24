use cantrip_api::*;
use cantrip_mechanics::{convert, effects, living_metal::LIVING_METAL, more_than_meets_the_eye, triggers};
use cantrip_oracle as oracle;

/// "You may convert Ratchet. When you do, ..." (CR 603.12): only a conversion that happened triggers it, so of several of these on the
/// stack one returns a card (CR 701.28f).
fn may_convert_and_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if convert::may_convert_self(g, item)? {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

/// "Target artifact card with mana value less than or equal to the amount of life you gained this turn from your graveyard" (CR
/// 115.1, 608.2b): the life is counted as the target is chosen and again as the ability resolves.
fn artifact_card_worth_the_life_gained(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone == Zone::graveyard(asker.controller)
        && q.chars(id).is(CardType::Artifact)
        && q.mana_value(id) <= q.history().life_gained(asker.controller))
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        triggers::NONTOKEN_ARTIFACT_YOU_CONTROL_PUT_INTO_GRAVEYARD,
        convert::convert_self,
        "Whenever one or more nontoken artifacts you control are put into a graveyard from the battlefield, convert Ratchet. This ability triggers only once each turn.",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::RATCHET_RESCUE_RACER
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{1}{W}"), "More Than Meets the Eye {1}{W} (You may cast this card converted for {1}{W}.)")],
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        may_convert_and_return,
        "Whenever you gain life, you may convert Ratchet. When you do, return target artifact card with mana value less than or equal to the amount of life you gained this turn from your graveyard to the battlefield tapped.",
    )],
    delayed: &[delayed_trigger(
        effects::return_first_target_to_battlefield_tapped,
        "When you do, return target artifact card with mana value less than or equal to the amount of life you gained this turn from your graveyard to the battlefield tapped.",
    )
    .targets(&[target(artifact_card_worth_the_life_gained)])],
    back: Some(&BACK),
    ..oracle::RATCHET_FIELD_MEDIC
};
