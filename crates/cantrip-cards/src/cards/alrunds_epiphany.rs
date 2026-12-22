use cantrip_api::*;
use cantrip_mechanics::{foretell, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 blue Bird creature tokens with flying. Take an extra turn after this one. Exile Alrund's Epiphany." (CR 111.1,
/// 500.7). Exiling itself is its last instruction (CR 608.2c), so it goes to exile, not its owner's graveyard. Foretell {4}{U}{U}
/// (CR 702.143a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BLUE_BIRD_1_1, 2)?;
    g.end_sentence();
    g.add_extra_turns(item.controller, 1);
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{4}{U}{U}")),
    ..oracle::ALRUNDS_EPIPHANY
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_BIRD_1_1];
