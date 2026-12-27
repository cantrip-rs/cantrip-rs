use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Sense the Good — At the beginning of your end step, each player gains control of all creatures they own." (CR 613.1b, 108.3):
/// for each player in turn order from the controller, the creatures that player owns on the battlefield, taken back by them at once.
fn each_player_gains_control_of_the_creatures_they_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    g.one_instruction(&mut |g| {
        for &player in &players {
            let owned: Vec<ObjectId> = g
                .state()
                .battlefield()
                .iter()
                .copied()
                .filter(|&id| g.obj(id).owner == player && g.chars(id).is(CardType::Creature))
                .collect();
            g.gain_control_of_all(item.object, &owned, player, Duration::Indefinite);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            tokens::create_a_treasure,
            "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a Treasure token.",
        )
        .condition(history::you_cast_a_noncreature_spell_this_turn),
        triggered(
            triggers::YOUR_END_STEP,
            each_player_gains_control_of_the_creatures_they_own,
            "Sense the Good — At the beginning of your end step, each player gains control of all creatures they own.",
        ),
    ],
    ..oracle::ALICIA_MASTERS_SKILLED_SCULPTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
