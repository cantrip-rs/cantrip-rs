use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, the_ring};
use cantrip_oracle as oracle;

/// "I, II - Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle." (CR 701.23):
/// finding none is allowed (CR 701.23b), and the library is shuffled either way.
fn seek(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::LEGENDARY_CREATURE_CARD, true)?;
    Ok(())
}

/// "III - Creatures you control gain double strike until end of turn. The Ring tempts you." (CR 611.2c, 701.54a): the
/// creatures there as the chapter resolves, then the Ring.
fn charge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain(g, item, &[Keyword::DoubleStrike]);
    g.end_sentence();
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, seek, "I, II \u{2014} Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle."),
        chapter(2, seek, "I, II \u{2014} Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle."),
        chapter(3, charge, "III \u{2014} Creatures you control gain double strike until end of turn. The Ring tempts you."),
    ],
    ..oracle::WAR_OF_THE_LAST_ALLIANCE
};
