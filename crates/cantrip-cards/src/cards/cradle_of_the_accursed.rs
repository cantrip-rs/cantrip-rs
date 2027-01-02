use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}, {T}").and(SACRIFICE_THIS),
            tokens::create_zombies::<1>,
            "{3}, {T}, Sacrifice this land: Create a 2/2 black Zombie creature token. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::CRADLE_OF_THE_ACCURSED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
