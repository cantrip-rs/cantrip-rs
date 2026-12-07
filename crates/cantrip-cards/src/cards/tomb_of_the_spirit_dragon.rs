use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}, {T}: You gain 1 life for each colorless creature you control." (CR 119.3, 105.2c): the creatures are counted as the
/// ability resolves (the ruling), face-down ones included, judged on what the layers make them.
fn gain_life_for_each_colorless_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colorless = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.colors.is_empty()
        })
        .count();
    effects::gain_life(g, item, colorless as i32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}").and(TAP),
            gain_life_for_each_colorless_creature,
            "{2}, {T}: You gain 1 life for each colorless creature you control.",
        ),
    ],
    ..oracle::TOMB_OF_THE_SPIRIT_DRAGON
};
