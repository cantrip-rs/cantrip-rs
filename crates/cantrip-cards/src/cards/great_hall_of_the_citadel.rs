use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast legendary spells." Each mana is a
/// color chosen as the ability resolves, repeats allowed (CR 106.1a), and pays only for casting a spell that is legendary
/// (CR 106.6, 205.4a) - of any card type, never for an ability.
fn add_two(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana_in_any_combination_with(asker, ColorSet(0b11111), 2, Some(ManaRestriction::LegendarySpells), ManaLasts::Step)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            cost("{1}, {T}"),
            add_by(add_two).yields_any(2).only_for(ManaRestriction::LegendarySpells),
            "{1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast legendary spells.",
        ),
    ],
    ..oracle::GREAT_HALL_OF_THE_CITADEL
};
