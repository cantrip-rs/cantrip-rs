use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, choose, triggers};
use cantrip_oracle as oracle;

const COUNTERS: [CounterKind; 4] = [CounterKind::PlusOne, CounterKind::FirstStrike, CounterKind::Vigilance, CounterKind::Menace];

fn put_the_counter_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let picked = choose::one_of(g, item.controller, item.object, COUNTERS.iter().copied().map(Label::Counter).collect())?;
    g.add_counters(item.object, COUNTERS[picked as usize], 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        put_the_counter_you_choose,
        "At the beginning of combat on your turn, put your choice of a +1/+1, first strike, vigilance, or menace counter on Me.",
    )],
    // "Counters remain on Me as it moves to any zone other than a player's hand or library." (CR 122.2, 101.1)
    counters_remain: true,
    // "You may cast this card from your graveyard by discarding two cards in addition to paying its other costs." (CR 113.6e-f,
    // 601.3, 118.8)
    exile_casts: &[ExileCast {
        text: "Cast from your graveyard by discarding two cards",
        additional: discard_cards(2),
        ..cast_from_your_graveyard::PERMISSION
    }],
    ..oracle::ME_THE_IMMORTAL
};
