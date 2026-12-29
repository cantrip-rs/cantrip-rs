use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// The intervening "if another Human entered the battlefield under your control this turn" (CR 603.4, 603.6a): judged as it
/// entered, whatever has happened to it since; Éowyn herself is not another. The type is read through the words of her text
/// (CR 612.2). Checked as combat begins and again as the ability resolves.
fn another_human_entered(q: &dyn Query, asker: &Asker) -> bool {
    let human = q.words(asker.source).subtype(Subtype::Human);
    q.history().entered().any(|e| e.permanent != asker.source && e.controller == asker.controller && e.chars(q).has_subtype(human))
}

/// "Create two 2/2 red Human Knight creature tokens with trample and haste. Then if you control six or more Humans, draw a
/// card." The Humans are counted after the tokens are made (CR 608.2c, 608.2h).
fn knights_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_KNIGHT, 2)?;
    g.end_sentence();
    let human = g.words(item.object).subtype(Subtype::Human);
    if permanents_with_subtype_you_control(g, item.controller, human) >= 6 {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        knights_then_draw,
        "At the beginning of combat on your turn, if another Human entered the battlefield under your control this turn, create two 2/2 red Human Knight creature tokens with trample and haste. Then if you control six or more Humans, draw a card.",
    )
    .condition(another_human_entered)],
    ..oracle::OWYN_SHIELDMAIDEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_KNIGHT];
