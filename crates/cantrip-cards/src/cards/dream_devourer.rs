use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you foretell a card" (CR 702.143a, 603.2): the special action alone, by this creature's controller; a card
/// becoming foretold by an effect, or being cast from exile later, is none.
fn you_foretell_a_card(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Foretold { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Each nonland card in your hand without foretell has foretell. Its foretell cost is equal to its mana cost reduced by {2}."
/// is `PlayRule::HandForetell` (CR 702.143a, 118.7a); a card foretold by it stays castable for that cost whatever becomes of
/// this creature.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::HandForetell],
    abilities: &[triggered(
        when_asked(EventMask::FORETOLD, you_foretell_a_card),
        effects::this_gets::<2, 0>,
        "Whenever you foretell a card, this creature gets +2/+0 until end of turn.",
    )],
    ..oracle::DREAM_DEVOURER
};
