use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{4}{R}, {T}, Sacrifice this land: Create three Junk tokens." (CR 602.2b, 111.10): the cost is paid in full, including the
/// tap and the sacrifice of this land, before the three tokens are made together as one event under the ability's controller.
fn create_three_junk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::JUNK, 3, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}{R}").and(TAP).and(SACRIFICE_THIS), create_three_junk, "{4}{R}, {T}, Sacrifice this land: Create three Junk tokens."),
    ],
    ..oracle::JUNKTOWN
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
