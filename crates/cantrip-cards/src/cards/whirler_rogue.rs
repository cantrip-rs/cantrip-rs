use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, targets, tokens, triggers, untapped_you_control};
use cantrip_oracle as oracle;

/// "When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying" (CR 111.1, 603.6a).
fn create_two_thopters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::THOPTER, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_two_thopters,
            "When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying.",
        ),
        ability(
            Cost::tap_untapped(2, untapped_you_control::<{ card_types(&[CardType::Artifact]) }>),
            effects::target_creature_cant_be_blocked_this_turn,
            "Tap two untapped artifacts you control: Target creature can't be blocked this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::WHIRLER_ROGUE
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
