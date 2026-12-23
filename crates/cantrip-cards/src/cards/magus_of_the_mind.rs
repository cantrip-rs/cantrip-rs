use cantrip_api::*;
use cantrip_mechanics::{history, library};
use cantrip_oracle as oracle;

/// "Shuffle your library, then exile the top X cards, where X is one plus the number of spells cast this turn. Until end of turn,
/// you may play lands and cast spells from among cards exiled this way without paying their mana costs" (CR 701.24, 406.2,
/// 601.2b). The ability itself is not a spell, so it is not counted. Each card exiled this way is granted the play at no cost
/// (CR 118.9) until the cleanup step, a land under the ordinary land-play rules.
fn shuffle_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.shuffle(you);
    let x = 1 + history::spells_cast_this_turn(g);
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    library::exile_top_may_play(g, you, x, you, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}, {T}").and(SACRIFICE_THIS),
        shuffle_and_exile,
        "{U}, {T}, Sacrifice this creature: Shuffle your library, then exile the top X cards, where X is one plus the number of spells cast this turn. Until end of turn, you may play lands and cast spells from among cards exiled this way without paying their mana costs.",
    )],
    ..oracle::MAGUS_OF_THE_MIND
};
