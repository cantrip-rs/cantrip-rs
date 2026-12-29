use cantrip_api::*;
use cantrip_mechanics::{statics, unearth};
use cantrip_oracle as oracle;

/// "Each creature card in your graveyard that's a Cleric, Rogue, Warrior, and/or Wizard" (CR 205.3m, 109.2a): a creature card in the
/// graveyard of this permanent's controller with at least one of those creature types, each a word of this permanent's text (CR 612.2).
fn cleric_rogue_warrior_or_wizard_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::graveyard(q.state().obj(source).controller)
        && so_far.is(CardType::Creature)
        && [Subtype::Cleric, Subtype::Rogue, Subtype::Warrior, Subtype::Wizard]
            .into_iter()
            .any(|s| so_far.has_subtype(q.words(source).subtype(s)))
}

/// The granted unearth {1}{B} is `delayed` ability 1; the exile at the next end step is ability 0 (as on Dregscape Sliver).
pub static CARD: CardDef = CardDef {
    delayed: &[unearth::EXILE, unearth::ability(mana("{1}{B}"), "Unearth {1}{B}")],
    statics: &[static_ability(
        Layer::Ability,
        cleric_rogue_warrior_or_wizard_card_in_your_graveyard,
        statics::has_delayed_ability::<1>,
        "Each creature card in your graveyard that's a Cleric, Rogue, Warrior, and/or Wizard has unearth {1}{B}.",
    )
    .everywhere()],
    ..oracle::SOLEMN_DOOMGUIDE
};
