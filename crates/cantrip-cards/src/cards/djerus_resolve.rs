use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "Untap target creature. Prevent all damage that would be dealt to it this turn." (CR 701.26a, 615.1, 611.2a): the creature
/// untaps and the prevention is about it until end of turn. Both halves use the one target, so if it is gone as this resolves
/// (CR 608.2b) neither happens. Cycling is CR 702.29a.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_targets(g, item)?;
    prevention::all_to_target_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to it this turn.")],
    ..oracle::DJERUS_RESOLVE
};
