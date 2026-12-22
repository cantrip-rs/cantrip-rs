use cantrip_api::*;
use cantrip_mechanics::{double, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card with mana value 3 or less from your graveyard to the battlefield." (CR 110.2a, 608.2b, 202.3):
/// the first target under the controller of the spell, the target checked again as the spell resolves, and mana value read
/// from the card in the graveyard.
pub static REVIVAL: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD],
        effects::return_first_target_to_battlefield,
    ),
    ..oracle::REVIVAL
};

/// "Double your life total. Target opponent loses half their life, rounded up." Two instructions in order (CR 608.2c): your
/// life total is doubled (CR 701.10d), then the targeted opponent loses half their life, rounded up (CR 107.1a, 119.3).
fn revenge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::life_total(g, item.controller);
    if let Some(opponent) = targets::player(g, item, 0) {
        effects::lose_half_their_life(g, opponent);
    }
    Ok(())
}

pub static REVENGE: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], revenge),
    ..oracle::REVENGE
};

pub static CARD: CardDef = CardDef { split: Some((&REVIVAL, &REVENGE)), ..oracle::REVIVAL_REVENGE };
pub static EXTRA: &[&CardDef] = &[&REVIVAL, &REVENGE];
