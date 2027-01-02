use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library};
use cantrip_oracle as oracle;

static DEAL: Question = Question::new(
    "SparkDamage",
    "have {source} deal damage to the target creature equal to the exiled card's mana value?",
    "If you don't, you may play that card until end of turn",
    "Deal damage",
    "Keep the card",
);

/// "Choose target creature. Exile the top card of your library. You may have Spark of Creativity deal damage to that creature
/// equal to the exiled card's mana value. If you don't, you may play that card until end of turn." (CR 701.13a, 608.2d,
/// 611.2a): the card is seen before the choice, which is offered for a mana value of 0 too; with an empty library there is
/// no card and nothing to choose. An illegal target stops the whole spell (CR 608.2b), so nothing is exiled then.
fn spark(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let top = top_of_library(g, you, 1);
    let exiled = g.exile_all(&top);
    g.end_sentence();
    let Some(&card) = exiled.first() else { return Ok(()) };
    if effects::ask_may(g, you, item.object, Purpose::Ask(&DEAL))? {
        let amount = g.mana_value(card);
        g.damage(item.object, Target::Object(creature), amount);
    } else {
        g.allow_play(card, you, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], spark), ..oracle::SPARK_OF_CREATIVITY };
