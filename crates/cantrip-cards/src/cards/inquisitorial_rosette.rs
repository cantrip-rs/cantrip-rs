use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{combat, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 white Astartes Warrior creature token with vigilance that's attacking. Then attacking creatures gain menace until end
/// of turn." (CR 508.4, 611.2c): untapped, attacking the player, planeswalker or battle its controller chooses (the ruling). Every
/// creature attacking then gains menace, the token too and whoever controls it.
fn an_agent_joins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let token = g.card_id(&tokens::ASTARTES_WARRIOR);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, token, 1, false)?;
    g.end_sentence();
    let attacking: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &id in &attacking {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Menace);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS,
            an_agent_joins,
            "Inquisition Agents \u{2014} Whenever equipped creature attacks, create a 2/2 white Astartes Warrior creature token with vigilance that's attacking. Then attacking creatures gain menace until end of turn.",
        ),
        equip(mana("{3}"), "Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::INQUISITORIAL_ROSETTE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ASTARTES_WARRIOR];
