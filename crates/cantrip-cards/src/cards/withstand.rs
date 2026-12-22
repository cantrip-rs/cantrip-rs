use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage that would be dealt to any target this turn" (CR 615.7): a shield of 3 on the target, used up 1
/// for each 1 damage it prevents, from any source, until end of turn. Then the card
/// (CR 608.2c), as Withstand resolves.
fn withstand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 3);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], withstand),
    granted_preventions: &[
        prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt to any target this turn."),
    ],
    ..oracle::WITHSTAND
};
