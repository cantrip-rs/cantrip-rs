use cantrip_api::*;
use cantrip_mechanics::attach::{equip, source_remains_attached_to_it};
use cantrip_mechanics::exile_target_until_leaves_effect;
use cantrip_mechanics::{choose, select, targets};
use cantrip_mechanics::triggers::{THIS_BECOMES_ATTACHED_TO_A_CREATURE, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "That creature becomes a copy of a creature card exiled with this Equipment" (CR 707.2, 611.2b, 607.2a). The Equipment is
/// a new object each time it enters, and each instance of its enters ability exiles at most one card (an "up to one"
/// target); a creature card is read in exile as it is (a token has ceased to exist, and a card that left is no longer
/// exiled with it). With none the creature is left as it is. Where the enters ability triggered more than once
/// (Panharmonicon) and exiled several creature cards, the controller chooses one of them each time this resolves (CR 607.3;
/// the rulings); a lone one is no choice.
fn become_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let creature_cards: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&c| g.chars(c).is(CardType::Creature)).collect();
    let card = match creature_cards[..] {
        [] => return Ok(()),
        [card] => card,
        _ => {
            let rule = select::creature_cards(select::exactly(1));
            let Some(&card) = choose::select(g, item.controller, item.object, Purpose::CopyWhich, creature_cards, rule)?.first() else { return Ok(()) };
            card
        }
    };
    let values = g.copiable_values(card);
    g.become_copy(item.object, creature, values, values, Duration::AsLongAs(g.card_id(&CARD), 0));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            exile_target_until_leaves_effect,
            "When this Equipment enters, exile up to one target creature until this Equipment leaves the battlefield.",
        )
        .targets(&[targets::CREATURE.optional()]),
        triggered(
            THIS_BECOMES_ATTACHED_TO_A_CREATURE,
            become_copy,
            "Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains attached to it, that creature becomes a copy of a creature card exiled with this Equipment.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    lasting: &[Lasting { text: "{source} remains attached to it", holds: source_remains_attached_to_it }],
    ..oracle::ASSIMILATION_AEGIS
};
