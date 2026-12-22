use cantrip_api::*;
use cantrip_mechanics::{prowl, tokens};
use cantrip_oracle as oracle;

/// "Create X 1/1 black Faerie Rogue creature tokens with flying, where X is the damage dealt to your opponents this turn. If this
/// spell's prowl cost was paid, take an extra turn after this one." (CR 120.3, 608.2h, 500.7): every damage, combat or not, by any
/// source, to each other player, one who has since left the game included (the ruling), so `opponents()` is not asked.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g.history().damage_dealt().filter(|d| matches!(d.target, Target::Player(p) if p != you)).map(|d| d.amount).sum();
    tokens::create(g, you, &tokens::FAERIE_ROGUE, x)?;
    g.end_sentence();
    if prowl::paid(g, item.object) {
        g.add_extra_turns(you, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[prowl::way(mana("{5}{U}"), "Prowl {5}{U}")],
    spell: spell(&[], effect),
    ..oracle::NOTORIOUS_THRONG
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE_ROGUE];
