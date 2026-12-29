use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Each sentence is one instruction, in the text's order (CR 608.2c). The creatures that gain hexproof and indestructible are those
/// on the battlefield now, and none that comes later (CR 611.2c). The rest is about the players (CR 702.11c, 119.8, 104.2b, 104.3):
/// every one still in the game, the caster and opponents alike, for the turn.
fn everybody_lives(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    instruction(g, |g| {
        for creature in creatures {
            effects::gain_hexproof_and_indestructible_until_end_of_turn(g, item.object, creature);
        }
    });
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    instruction(g, |g| {
        for &player in &players {
            g.add_player_effect(player, item.object, EffectKind::PlayerHexproof, Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    instruction(g, |g| {
        for &player in &players {
            for rule in [EffectKind::CantLoseLife(player), EffectKind::CantLoseGame(player), EffectKind::CantWinGame(player)] {
                g.add_player_effect(item.controller, item.object, rule, Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], everybody_lives), ..oracle::EVERYBODY_LIVES };
