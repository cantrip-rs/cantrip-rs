use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

fn create_a_robot_villain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ROBOT_VILLAIN, 1)?;
    Ok(())
}

/// "Whenever another artifact is put into your graveyard from the battlefield or an artifact card is put into your graveyard from
/// anywhere other than the battlefield" (CR 603.2, 603.10a, 109.2): from the battlefield any other artifact of yours, a token too,
/// as it last was; from anywhere else only a card (CR 111.7), as it is in the graveyard. An artifact card under a merged permanent
/// that is no artifact came from the battlefield too (CR 731.3, `Event::moved_from`), and is neither.
fn an_artifact_reaches_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let another = |q: &dyn Query, id: ObjectId| id != me.source && q.chars(id).is(CardType::Artifact);
    if triggers::dying_into_your_graveyard(q, me, event, another).is_some() {
        return Fired::PLAIN;
    }
    let Event::ZoneChange { new, to, .. } = *event else { return None };
    let card = event.moved_from() != Some(Zone::BATTLEFIELD) && to == Zone::graveyard(me.controller) && q.obj(new).is_card();
    if card && q.chars(new).is(CardType::Artifact) { Fired::PLAIN } else { None }
}

/// Flying is printed.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            create_a_robot_villain,
            "Whenever Ultron enters or attacks, create a 2/2 colorless Robot Villain artifact creature token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_artifact_reaches_your_graveyard),
            effects::each_opponent_loses_1_life,
            "Whenever another artifact is put into your graveyard from the battlefield or an artifact card is put into your graveyard from anywhere other than the battlefield, each opponent loses 1 life.",
        ),
    ],
    ..oracle::ULTRON_THE_ANNIHILATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROBOT_VILLAIN];
