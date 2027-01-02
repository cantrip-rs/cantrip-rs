use cantrip_api::*;
use cantrip_mechanics::{crew::crew, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Attacking creatures you control gain flying until end of turn." (CR 611.2c): those attacking as it resolves, and no creature
/// that attacks or enters attacking later.
fn attackers_gain_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.is_attacking(id) && g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for &id in &attackers {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Flying);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_astartes_warriors::<2>, "When this Vehicle enters, create two 2/2 white Astartes Warrior creature tokens with vigilance."),
        triggered(triggers::THIS_ATTACKS, attackers_gain_flying, "Whenever this Vehicle attacks, attacking creatures you control gain flying until end of turn."),
        crew(2, "Crew 2"),
    ],
    ..oracle::THUNDERHAWK_GUNSHIP
};

pub static EXTRA: &[&CardDef] = &[&tokens::ASTARTES_WARRIOR];
