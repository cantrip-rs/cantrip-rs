use cantrip_api::*;
use cantrip_mechanics::{effects, your_creatures_have_total_power_at_least};
use cantrip_oracle as oracle;

/// "Add two mana in any combination of colors. Spend this mana only to cast creature spells." (CR 106.1a, 106.6): each mana
/// is a color chosen as the ability resolves.
fn add_two_for_creature_spells(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana_in_any_combination_with(asker, ColorSet(0b11111), 2, Some(ManaRestriction::CREATURE_SPELLS), ManaLasts::Step)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_by(add_two_for_creature_spells).yields_any(2).only_for(ManaRestriction::CREATURE_SPELLS),
            "{T}: Add two mana in any combination of colors. Spend this mana only to cast creature spells.",
        ),
        ability(
            cost("{9}{G}{G}, {T}"),
            effects::each_life_total_becomes_their_creature_count,
            "Formidable \u{2014} {9}{G}{G}, {T}: Each player's life total becomes the number of creatures they control. Activate only if creatures you control have total power 8 or greater.",
        )
        .condition(your_creatures_have_total_power_at_least::<8>),
    ],
    ..oracle::SHAMAN_OF_FORGOTTEN_WAYS
};
