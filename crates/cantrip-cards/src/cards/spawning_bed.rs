use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{6}").and(TAP).and(SACRIFICE_THIS),
            tokens::create_eldrazi_scions::<3>,
            "{6}, {T}, Sacrifice this land: Create three 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\"",
        ),
    ],
    ..oracle::SPAWNING_BED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
