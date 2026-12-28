use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, tokens::create_a_treasure, "Whenever Kellogg attacks, create a Treasure token."),
        ability(
            sacrifice(5, targets::filters::treasure),
            effects::gain_control_of_target_while_you_control_source,
            "Sacrifice five Treasures: Gain control of target creature for as long as you control Kellogg. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE])
        .sorcery_speed(),
    ],
    ..oracle::KELLOGG_DANGEROUS_MIND
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
