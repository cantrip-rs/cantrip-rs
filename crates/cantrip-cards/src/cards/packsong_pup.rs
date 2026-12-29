use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control another Wolf or Werewolf" (CR 603.4, 205.3m): any permanent but this one, the types read through this card's
/// words (`targets::is_wolf_or_werewolf`).
fn you_control_another_wolf_or_werewolf(q: &dyn Query, me: &Asker) -> bool {
    q.permanents_of(me.controller).into_iter().any(|id| id != me.source && targets::is_wolf_or_werewolf(q, me.source, id))
}

/// "At the beginning of combat on your turn, if you control another Wolf or Werewolf, put a +1/+1 counter on this creature." and
/// "When this creature dies, you gain life equal to its power." (CR 603.4, 113.7a, 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::plus_one_counter_on_this,
            "At the beginning of combat on your turn, if you control another Wolf or Werewolf, put a +1/+1 counter on this creature.",
        )
        .condition(you_control_another_wolf_or_werewolf),
        triggered(triggers::THIS_DIES, effects::gain_life_equal_to_its_power, "When this creature dies, you gain life equal to its power."),
    ],
    ..oracle::PACKSONG_PUP
};
