use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Create that many 1/1 white Bird creature tokens with flying, then put a +1/+1 counter on Falcon and Redwing." (CR 111.1,
/// 122.1, 608.2c): "that many" is the combat damage dealt (the trigger's `data[0]`); the counter is its own instruction, and
/// there is none to put it on once Falcon and Redwing is gone (CR 400.7), the Birds being made all the same.
fn birds_then_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BIRD, item.data[0])?;
    g.end_sentence();
    effects::plus_one_counter_on_this(g, item)
}

/// Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        birds_then_a_counter,
        "Whenever Falcon and Redwing deal combat damage to a player, create that many 1/1 white Bird creature tokens with flying, then put a +1/+1 counter on Falcon and Redwing.",
    )],
    ..oracle::FALCON_AND_REDWING
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
