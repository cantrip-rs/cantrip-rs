use cantrip_api::*;
use cantrip_mechanics::{clash, prevention};
use cantrip_oracle as oracle;

/// "Creatures that player controls" (CR 611.2c): asked as the rule is read, so it takes in those that arrive under that player's
/// control later.
fn creatures_they_control(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && about.player() == Some(q.controller(id))
}

/// "Prevent all combat damage that would be dealt this turn. Clash with an opponent. If you win, creatures that player controls
/// don't untap during the player's next untap step." (CR 615.1, 701.30, 502.3): "that player" is the opponent clashed with.
fn prevent_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_this_turn(g, item, 0);
    let clash = clash::with_an_opponent(g, item)?;
    if let (true, Some(player)) = (clash.won, clash.opponent) {
        g.add_lasting_rule(item, 0, Target::Player(player), Duration::DuringNextUntapStepOf(player));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_and_clash),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    lasting_rules: &[LastingRule {
        text: "Creatures that player controls don't untap during the player's next untap step.",
        rule: LastingRuleKind::DoesntUntap,
        applies: creatures_they_control,
    }],
    ..oracle::POLLEN_LULLABY
};
