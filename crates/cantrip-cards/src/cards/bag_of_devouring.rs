use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets::filters, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice another nontoken artifact or creature" (CR 701.21a, 603.10a): a nontoken artifact or creature of yours
/// that a sacrifice moved from the battlefield, read as it was when it left. Not this artifact: it is "another".
fn you_sacrifice_another_nontoken_artifact_or_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = triggers::sacrificed_by(q, me.controller, event)?;
    let chars = q.chars(sacrificed);
    if sacrificed != me.source && !q.obj(sacrificed).token && (chars.is(CardType::Creature) || chars.is(CardType::Artifact)) {
        Fired::about(Target::Object(sacrificed))
    } else {
        None
    }
}

/// "Exile it" (CR 400.7e, 607.2a): the sacrificed card, found in its owner's graveyard, is exiled with this artifact. A card that
/// is anywhere else - exiled instead by Rest in Peace, say - is not exiled with it (ruling 2021-07-23).
fn exile_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    let cards: Vec<ObjectId> = g.found_all_after_move(card).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Graveyard)).collect();
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "Roll a d10. Return up to X cards from among cards exiled with this artifact to their owners' hands, where X is the result"
/// (CR 608.2c): the controller chooses up to X of the cards exiled with the artifact, which was sacrificed to pay for it.
/// With nothing exiled the roll is made and nothing returns; a result below zero is zero (CR 107.1b).
fn roll_and_return_up_to_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.roll_die(item.controller, 10).result.max(0) as u32;
    let exiled = g.exiled_with(g.linked(item));
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, exiled, select::cards(select::up_to(x)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_another_nontoken_artifact_or_creature),
            exile_that_card,
            "Whenever you sacrifice another nontoken artifact or creature, exile it.",
        ),
        ability(
            cost("{2}").and(TAP).and(sacrifice(1, filters::another_creature_or_artifact)),
            effects::draw_a_card,
            "{2}, {T}, Sacrifice another artifact or creature: Draw a card.",
        ),
        ability(
            cost("{3}").and(TAP).and(SACRIFICE_THIS),
            roll_and_return_up_to_x,
            "{3}, {T}, Sacrifice this artifact: Roll a d10. Return up to X cards from among cards exiled with this artifact to their owners' hands, where X is the result.",
        ),
    ],
    ..oracle::BAG_OF_DEVOURING
};
