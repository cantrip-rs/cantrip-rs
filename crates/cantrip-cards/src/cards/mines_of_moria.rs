use cantrip_api::*;
use cantrip_mechanics::lands::enters_tapped_unless_you_control_a_legendary_creature;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control_a_legendary_creature),
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        // "Exile three cards from your graveyard" is a cost (CR 118.8, 602.2b): paid as the ability is activated, before it resolves.
        ability(
            cost("{3}{R}").and(TAP).and(exile_from_graveyard(3)),
            tokens::create_two_treasures,
            "{3}{R}, {T}, Exile three cards from your graveyard: Create two Treasure tokens.",
        ),
    ],
    ..oracle::MINES_OF_MORIA
};

/// The two Treasure tokens the ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
