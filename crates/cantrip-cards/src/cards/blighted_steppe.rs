use cantrip_api::*;
use cantrip_mechanics::creatures_you_control;
use cantrip_oracle as oracle;

/// "You gain 2 life for each creature you control." (CR 608.2h, the ruling): counted as the ability resolves.
fn gain_two_life_for_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control(g, item.controller) as i32;
    g.gain_life(item.controller, 2 * creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}{W}, {T}").and(SACRIFICE_THIS),
            gain_two_life_for_each_creature,
            "{3}{W}, {T}, Sacrifice this land: You gain 2 life for each creature you control.",
        ),
    ],
    ..oracle::BLIGHTED_STEPPE
};
