use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls attacks during its controller's next combat phase if able" (CR 508.1d, 611.2c): the
/// lasting rule about the creature runs through the end of combat step of its controller's next combat (CR 611.2a), whose turn
/// it is read as the ability resolves, not the turn the land entered. Nothing happens if the target is gone (CR 608.2b).
fn target_creature_attacks_during_its_controllers_next_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let q: &dyn Query = g;
    let controller = q.controller(creature);
    g.add_lasting_rule(
        item,
        0,
        Target::Object(creature),
        Duration::UntilEndOfNextStepOf { step: Step::EndOfCombat, player: Some(controller) },
    );
    Ok(())
}

/// "Untap this creature. It gains hexproof until end of turn." (CR 701.26b, 702.11b, 611.2a) as the effect of an ability that
/// returned a land to its owner's hand as its cost (CR 118.3): neither does anything to a creature that has left (CR 400.7).
fn untap_this_and_gain_hexproof(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_self(g, item)?;
    g.end_sentence();
    effects::this_gains_until_end_of_turn(g, item, Keyword::Hexproof)
}

pub static CARD: CardDef = CardDef {
    lasting_rules: &[LastingRule {
        text: "target creature an opponent controls attacks during its controller's next combat phase if able.",
        ..combat::MUST_ATTACK_THIS_TURN
    }],
    abilities: &[
        ability(
            Cost::return_to_hand(1, targets::filters::land),
            untap_this_and_gain_hexproof,
            "Return a land you control to its owner's hand: Untap this creature. It gains hexproof until end of turn.",
        ),
        triggered(
            triggers::LANDFALL,
            target_creature_attacks_during_its_controllers_next_combat,
            "Landfall \u{2014} Whenever a land you control enters, target creature an opponent controls attacks during its controller's next combat phase if able.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::TRENCH_BEHEMOTH
};
