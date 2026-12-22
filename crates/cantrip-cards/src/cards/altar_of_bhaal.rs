use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The 4/1 black Skeleton creature token with menace.
pub static SKELETON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Menace]),
    text: "Menace",
    ..token!(Skeleton)
};

/// The Adventure, Bone Offering: "Create a tapped 4/1 black Skeleton creature token with menace."
fn create_tapped_skeleton(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &SKELETON, 1).map(|_| ())
}

pub static BONE_OFFERING: CardDef = CardDef {
    spell: spell(&[], create_tapped_skeleton),
    ..oracle::BONE_OFFERING
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}, {T}").and(exile_permanents(1, filters::creature)),
        effects::return_first_target_to_battlefield,
        "{2}{B}, {T}, Exile a creature you control: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.",
    )
    .sorcery_speed()
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    adventure: Some(&BONE_OFFERING),
    ..oracle::ALTAR_OF_BHAAL
};

pub static EXTRA: &[&CardDef] = &[&BONE_OFFERING, &SKELETON];
