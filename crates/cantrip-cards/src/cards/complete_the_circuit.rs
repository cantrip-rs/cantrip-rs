use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, triggers};
use cantrip_oracle as oracle;

/// "You may cast sorcery spells this turn as though they had flash" (CR 702.8a, 601.3, 611.2c): a rule about the player until the turn
/// ends, of sorcery spells alone, so another spell and an ability activated only as a sorcery keep their times (the ruling). Then the
/// delayed ability for the next instant or sorcery is set up (CR 603.7b).
fn flash_for_sorceries_and_copy_the_next_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sorceries = EffectKind::CastAsThoughFlash(TypeSet::of(&[CardType::Sorcery]));
    g.add_player_effect(item.controller, item.object, sorceries, Duration::EndOfTurn);
    g.end_sentence();
    delayed::watch_for_the_next::<0>(g, item)
}

/// The delayed ability (CR 603.7b, 707.10c): two copies of the next instant or sorcery spell cast this turn, neither of them cast, each
/// with its own choice of new targets.
const COPY_THE_NEXT_TWICE: AbilityDef = triggered(
    triggers::INSTANT_OR_SORCERY_YOU_CAST,
    |g, item| copy::copy_the_cast_spell_times(g, item, 2),
    "When you next cast an instant or sorcery spell this turn, copy that spell twice. You may choose new targets for the copies.",
);

pub static CARD: CardDef = CardDef {
    spell: spell(&[], flash_for_sorceries_and_copy_the_next_twice),
    delayed: &[COPY_THE_NEXT_TWICE],
    ..oracle::COMPLETE_THE_CIRCUIT
};
