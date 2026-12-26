use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const LOSES: &str = "Whenever this creature deals damage to an opponent, that player loses the game.";

/// "Until end of turn, creatures you control gain deathtouch and "Whenever this creature deals damage to an opponent, that player
/// loses the game."" (CR 611.2c): one effect, on the creatures you control as the ability resolves.
fn your_creatures_gain_both(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Deathtouch])), Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::creatures_you_control_get::<1, 0>, "+2: Creatures you control get +1/+0 until end of turn."),
        ability(loyalty(-3), effects::destroy_first_target, "\u{2212}3: Destroy target creature.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-10),
            your_creatures_gain_both,
            "\u{2212}10: Until end of turn, creatures you control gain deathtouch and \"Whenever this creature deals damage to an opponent, that player loses the game.\"",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::that_player_loses_the_game,
        LOSES,
    )],
    ..oracle::VRASKA_SCHEMING_GORGON
};
