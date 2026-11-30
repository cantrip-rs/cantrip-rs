use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on it, then create a number of 1/1 red Goblin creature tokens equal to Krenko's power" (CR 122.1,
/// 608.2c, 608.2h): the counter goes on only while Krenko is still the permanent that triggered (CR 400.7); the power is read
/// after it, as it last existed if Krenko has left the battlefield (ruling 2019-05-03).
fn counter_then_goblins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    tokens::create_equal_to_its_power(g, item, &tokens::GOBLIN)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        counter_then_goblins,
        "Whenever Krenko attacks, put a +1/+1 counter on it, then create a number of 1/1 red Goblin creature tokens equal to Krenko's power.",
    )],
    ..oracle::KRENKO_TIN_STREET_KINGPIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
