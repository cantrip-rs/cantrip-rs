use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage that would be dealt to any target this turn" (CR 615.7): a shield on the target, as this
/// card's granted prevention 0 says.
fn prevent_the_next_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], prevent_the_next_three),
    splice: Some(Splice::onto_arcane(cost("{1}{W}"))),
    // "You gain life equal to the damage prevented this way", as each damage event is prevented.
    granted_preventions: &[GrantedPreventionDef {
        gain_prevented: true,
        text: "Prevent the next 3 damage that would be dealt to any target this turn. You gain life equal to the damage prevented this way.",
        ..prevention::ANY_DAMAGE
    }],
    ..oracle::CANDLES_GLOW
};
