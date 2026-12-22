use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// Stand: "Prevent the next 2 damage that would be dealt to target creature this turn." (CR 615.7, 608.2b): a shield on the
/// creature, if it is still a legal target. The card lists `ANY_DAMAGE` as its granted prevention, index 0.
fn prevent_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 2);
    Ok(())
}

pub static STAND: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], prevent_two),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to target creature this turn.")],
    ..oracle::STAND
};

/// Deliver: "Return target permanent to its owner's hand." (CR 608.2).
pub static DELIVER: CardDef = CardDef { spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand), ..oracle::DELIVER };

pub static CARD: CardDef = CardDef { split: Some((&STAND, &DELIVER)), ..oracle::STAND_DELIVER };

pub static EXTRA: &[&CardDef] = &[&STAND, &DELIVER];
