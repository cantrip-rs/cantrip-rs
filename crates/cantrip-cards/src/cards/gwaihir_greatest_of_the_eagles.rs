use cantrip_api::*;
use cantrip_mechanics::history::you_gained_three_or_more_life_this_turn;
use cantrip_mechanics::triggers::{EACH_END_STEP, THIS_ATTACKS};
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target attacking creature gains flying until end of turn", of Gwaihir and of the Bird it makes.
const FLY: AbilityDef = triggered(
    THIS_ATTACKS,
    effects::first_target_gains_flying,
    "Whenever this creature attacks, target attacking creature gains flying until end of turn.",
)
.targets(&[targets::ATTACKING_CREATURE]);

/// The 3/3 white Bird creature token with flying and Gwaihir's attack ability (CR 111.3).
pub static BIRD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::first_target_gains_flying,
        "Whenever this token attacks, target attacking creature gains flying until end of turn.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..token!(Bird)
};

fn create_a_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BIRD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        FLY,
        triggered(
            EACH_END_STEP,
            create_a_bird,
            "At the beginning of each end step, if you gained 3 or more life this turn, create a 3/3 white Bird creature token with flying and \"Whenever this token attacks, target attacking creature gains flying until end of turn.\"",
        )
        .condition(you_gained_three_or_more_life_this_turn),
    ],
    ..oracle::GWAIHIR_GREATEST_OF_THE_EAGLES
};

pub static EXTRA: &[&CardDef] = &[&BIRD];
