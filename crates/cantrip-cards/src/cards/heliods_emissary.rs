use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, effects, statics, targets};
use cantrip_oracle as oracle;

/// Bestow {6}{W} (CR 702.103): as an Aura, the enchanted creature gets +3/+3 (CR 613.4c). Its attack trigger is the card's own and
/// the Aura keeps it: "Whenever this creature or enchanted creature attacks, tap target creature an opponent controls" (CR 508.1m,
/// 603.2). The target is chosen as the trigger goes on the stack (CR 603.3d).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::HELIODS_EMISSARY);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, bestow::this_or_enchanted_creature_attacks),
        effects::tap_targets,
        "Whenever this creature or enchanted creature attacks, tap target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<3, 3>,
        "Enchanted creature gets +3/+3.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{6}{W}"),
    ..oracle::HELIODS_EMISSARY
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
