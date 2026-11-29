use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any type that a land you control could produce." (CR 106.7, 605.1a): the types are those the
/// abilities of the lands its controller controls could produce now - through the layers and replacement effects, never
/// minding their costs, whether they can be activated or whether the land is tapped (the rulings) - and colorless is one
/// of them (CR 106.1b). Its controller chooses among them where there are more than one; with none (only other
/// Reflecting Pools, which can't help each other), it may still be activated and adds nothing (CR 106.5). The mana is
/// plain: no restriction or rider of a land's mana comes with it.
fn add_one_mana_of_any_type_a_land_you_control_could_produce(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let (mut colors, mut colorless) = (ColorSet::NONE, false);
    for land in g.permanents_of(asker.controller) {
        if g.chars(land).is(CardType::Land) {
            let (c, n) = g.producible_types(land);
            colors = ColorSet(colors.0 | c.0);
            colorless |= n;
        }
    }
    let mut types: Vec<Mana> = colors.iter().map(Color::mana).collect();
    if colorless {
        types.push(Mana::C);
    }
    let mana = match types.as_slice() {
        [] => return Ok(()),
        [m] => *m,
        _ => types[choose::one_of(g, asker.controller, asker.source, types.iter().copied().map(Label::ManaType).collect())? as usize],
    };
    g.add_mana(asker.controller, mana, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_one_mana_of_any_type_a_land_you_control_could_produce),
        "{T}: Add one mana of any type that a land you control could produce.",
    )],
    ..oracle::REFLECTING_POOL
};
