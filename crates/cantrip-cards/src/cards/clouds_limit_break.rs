use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, tiered};
use cantrip_oracle as oracle;

const MODES: &[ModeDef] = &[
    mode(effects::destroy_first_target, "Cross-Slash \u{2014} {0} \u{2014} Destroy target tapped creature.")
        .targets(&[targets::TAPPED_CREATURE])
        .cost(mana("{0}")),
    mode(effects::destroy_each_target, "Blade Beam \u{2014} {1} \u{2014} Destroy any number of target tapped creatures with different controllers.")
        .targets(&[targets::TAPPED_CREATURE.between(0, TargetSpec::ANY_NUMBER).together(select::CONTROLLED_BY_DIFFERENT_PLAYERS)])
        .cost(mana("{1}")),
    mode(effects::destroy_all_tapped_creatures, "Omnislash \u{2014} {3}{W} \u{2014} Destroy all tapped creatures.").cost(mana("{3}{W}")),
];

static MODAL: ModalDef = tiered::modal(MODES);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CLOUDS_LIMIT_BREAK };
