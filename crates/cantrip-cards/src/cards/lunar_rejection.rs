use cantrip_api::*;
use cantrip_mechanics::{cleave, lands, targets};
use cantrip_oracle as oracle;

/// "Target Wolf or Werewolf creature" (CR 115.1): both words are read through the spell's text (CR 612.2).
fn wolf_or_werewolf_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_of_subtype::<{ lands::sub(Subtype::Wolf) }>(q, asker, t) || targets::creature_of_subtype::<{ lands::sub(Subtype::Werewolf) }>(q, asker, t)
}

/// "Return target [Wolf or Werewolf] creature to its owner's hand. Draw a card."
fn return_target_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.return_to_hand(&[creature]);
    }
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

/// Cast for its cleave cost, the spell may target any creature (CR 702.148a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(wolf_or_werewolf_creature)], return_target_and_draw),
    ways: &[cleave::way(mana("{3}{U}"), "Cleave {3}{U}").targets(&[targets::CREATURE])],
    ..oracle::LUNAR_REJECTION
};
