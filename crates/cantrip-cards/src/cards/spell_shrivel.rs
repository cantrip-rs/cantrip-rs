use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_else_exile, devoid, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {4}. If that spell is countered this way, exile it instead of putting it
/// into its owner's graveyard" (CR 118.12): the payment is asked of the spell's controller, who may pay {4} to keep it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_unless_pays_else_exile(g, item, 0, mana("{4}"))
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::SPELL], effect),
    ..oracle::SPELL_SHRIVEL
};
