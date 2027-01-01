use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// "Add one mana of any color. Each player loses 1 life." (CR 605.1a): all one mana ability, so the life is lost at once (the ruling),
/// by every player together.
fn add_and_each_player_loses_1_life(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    g.end_sentence();
    let losses: Vec<(PlayerId, i32)> = g.state().apnap().map(|player| (player, 1)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

/// "If each player has 10 or less life" (CR 603.4): asked as it triggers and as it resolves (the ruling).
fn each_player_has_10_or_less(q: &dyn Query, _: &Asker) -> bool {
    q.state().apnap().all(|player| q.state().player(player).life <= 10)
}

fn each_opponent_loses_3_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 3);
    Ok(())
}

/// Flying and deathtouch are core keywords read from its characteristics.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, each_opponent_loses_3_life, "Whenever this creature attacks, each opponent loses 3 life.")],
    ..oracle::AURORA_OF_EMRAKUL
};

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_any_color(1).by(add_and_each_player_loses_1_life), "{T}: Add one mana of any color. Each player loses 1 life."),
        triggered(triggers::YOUR_UPKEEP, effects::transform_self, "At the beginning of your upkeep, if each player has 10 or less life, transform this artifact.")
            .condition(each_player_has_10_or_less),
    ],
    back: Some(&BACK),
    ..oracle::CRYPTOLITH_FRAGMENT
};
