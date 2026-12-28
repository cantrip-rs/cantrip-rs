use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, lands, offering, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When you cast this spell, create three 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."" (CR
/// 603.2) and "{1}{C}, Sacrifice an Eldrazi: This creature deals 2 damage to any target." The sacrificed Eldrazi may be this creature
/// or a Spawn (CR 701.21a): a permanent of the subtype Eldrazi, which Spawn tokens are. Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            triggers::CAST_THIS_SPELL,
            tokens::create_eldrazi_spawns::<3>,
            "When you cast this spell, create three 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\"",
        ),
        ability(
            cost("{1}{C}").and(sacrifice(1, offering::of_subtype::<{ lands::sub(Subtype::Eldrazi) }>)),
            effects::damage_first_target::<2>,
            "{1}{C}, Sacrifice an Eldrazi: This creature deals 2 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::SPAWN_GANG_COMMANDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
