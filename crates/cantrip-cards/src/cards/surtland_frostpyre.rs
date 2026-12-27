use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Scry 2. This land deals 2 damage to each creature."
fn scry_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_two(g, item)?;
    effects::damage_each_creature(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        ability(cost("{2}{U}{U}{R}").and(TAP).and(SACRIFICE_THIS), scry_then_damage, "{2}{U}{U}{R}, {T}, Sacrifice this land: Scry 2. This land deals 2 damage to each creature. Activate only as a sorcery.")
            .sorcery_speed(),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::SURTLAND_FROSTPYRE
};
