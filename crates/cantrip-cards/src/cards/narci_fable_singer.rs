use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice an enchantment" (CR 701.21a, 603.10a): an enchantment of yours that a sacrifice moved from the
/// battlefield, read as it was when it left.
fn you_sacrifice_an_enchantment(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = triggers::sacrificed_by(q, me.controller, event)?;
    if q.chars(sacrificed).is(CardType::Enchantment) { Fired::PLAIN } else { None }
}

/// "... each opponent loses X life and you gain X life, where X is that Saga's mana value." (CR 608.2h): read as the ability
/// resolves, as the Saga last was if it has left.
fn drain_the_sagas_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(saga) = item.subject.object() else { return Ok(()) };
    let x = g.mana_value(saga) as i32;
    g.each_opponent_loses_life(item.controller, x);
    g.gain_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_an_enchantment),
            |g, item| effects::draw(g, item, 1),
            "Whenever you sacrifice an enchantment, draw a card.",
        ),
        triggered(
            triggers::FINAL_CHAPTER_ABILITY_OF_YOUR_SAGA_RESOLVES,
            drain_the_sagas_mana_value,
            "Whenever the final chapter ability of a Saga you control resolves, each opponent loses X life and you gain X life, where X is that Saga's mana value.",
        ),
    ],
    ..oracle::NARCI_FABLE_SINGER
};
