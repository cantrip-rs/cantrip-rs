use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// The 3/3 green and white Phyrexian Hydra creature token with reach (CR 111.3, 111.4).
pub static HYDRA_REACH: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Reach]),
    ..token!(Phyrexian Hydra)
};

/// The 3/3 green and white Phyrexian Hydra creature token with lifelink.
pub static HYDRA_LIFELINK: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Lifelink]),
    ..HYDRA_REACH
};

/// "Create a 3/3 green and white Phyrexian Hydra creature token with reach and a 3/3 green and white Phyrexian Hydra
/// creature token with lifelink": one instruction, so the two enter together (CR 101.4).
fn create_hydras(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::tokens::create_one_of_each(g, item, &[&HYDRA_REACH, &HYDRA_LIFELINK])
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_nontoken_of_subtype_you_control_dies::<{ lands::sub(Subtype::Hydra) }>), create_hydras, "Whenever Polukranos or another nontoken Hydra you control dies, create a 3/3 green and white Phyrexian Hydra creature token with reach and a 3/3 green and white Phyrexian Hydra creature token with lifelink.")],
    ..oracle::POLUKRANOS_ENGINE_OF_RUIN
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}{W/P}"), effects::transform_self, "{6}{W/P}: Transform Polukranos Reborn. Activate only as a sorcery.").sorcery_speed()],
    back: Some(&BACK),
    ..oracle::POLUKRANOS_REBORN
};

pub static EXTRA: &[&CardDef] = &[&HYDRA_REACH, &HYDRA_LIFELINK];
