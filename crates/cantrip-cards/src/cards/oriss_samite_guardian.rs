use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, library, prevention, targets};
use cantrip_oracle as oracle;

const NAME: &str = "Oriss, Samite Guardian";

/// "Discard another card named Oriss, Samite Guardian" (CR 701.9a): a card of the activator's hand with that name (CR 201.2a).
/// Oriss is on the battlefield, so any such card is another.
fn card_named_oriss(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    library::object_names(q, card).contains(&NAME)
}

/// "Target player can't cast spells this turn, and creatures that player controls can't attack this turn" (CR 611.2c, 508.1c): the
/// second part changes no characteristics, so it is about whatever creatures the player controls as attackers are declared, those
/// that arrive later included.
fn player_cant_cast_and_creatures_cant_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_player_effect(item.controller, item.object, EffectKind::CantCastSpellsFrom(player, CastZones::ALL), Duration::EndOfTurn);
        g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, prevention::all_to_target_this_turn, "{T}: Prevent all damage that would be dealt to target creature this turn.")
            .targets(&[targets::CREATURE]),
        ability(
            discard(1, card_named_oriss),
            player_cant_cast_and_creatures_cant_attack,
            "Grandeur \u{2014} Discard another card named Oriss, Samite Guardian: Target player can't cast spells this turn, and creatures that player controls can't attack this turn.",
        )
        .targets(&[targets::PLAYER]),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to target creature this turn.")],
    lasting_rules: &[LastingRule {
        text: "Creatures that player controls can't attack this turn.",
        rule: LastingRuleKind::CantAttack,
        applies: lasting_rules::creatures_that_player_controls,
    }],
    ..oracle::ORISS_SAMITE_GUARDIAN
};
