use cantrip_api::*;
use cantrip_mechanics::history::a_player_lost_four_or_more_life;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

fn gets_three_three_and_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 3, 3, Keyword::Deathtouch)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{B}"), gets_three_three_and_deathtouch, "{2}{B}: This creature gets +3/+3 and gains deathtouch until end of turn."),
        triggered(
            triggers::YOUR_END_STEP,
            effects::plus_one_counter_on_this,
            "At the beginning of your end step, if a player lost 4 or more life this turn, put a +1/+1 counter on this creature.",
        )
        .condition(a_player_lost_four_or_more_life),
    ],
    ..oracle::KNIGHT_OF_THE_EBON_LEGION
};
