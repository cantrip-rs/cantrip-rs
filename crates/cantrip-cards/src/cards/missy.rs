use cantrip_api::*;
use cantrip_mechanics::{effects, face_down, triggers, villainous};
use cantrip_oracle as oracle;

/// "Whenever another nonartifact creature dies" (CR 700.4, 603.10a), whoever controlled it, as it last was on the battlefield; about it.
fn another_nonartifact_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { old, .. } if !q.chars(old).is(CardType::Artifact) => {
            triggers::another_creature_dies(q, me.source, event).and(Fired::about(Target::Object(old)))
        }
        _ => None,
    }
}

/// "Return it to the battlefield under your control face down and tapped. It's a 2/2 Cyberman artifact creature." (CR 708.2a, 110.2a,
/// 400.7): the card the creature became in the graveyard, if it is still there; every card of a merged creature (CR 731.3c), together.
fn return_it_as_a_cyberman(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    let mut cards: Vec<(ObjectId, PlayerId)> = g.found_all_after_move(died).into_iter().map(|card| (card, item.controller)).collect();
    cards.retain(|&(card, _)| g.obj(card).zone.is(ZoneKind::Graveyard));
    let cyberman = g.card_id(&face_down::CYBERMAN);
    g.put_all_onto_battlefield_face_down_as_tapped(&cards, cyberman)?;
    Ok(())
}

/// The first option of the villainous choice, as the player facing it reads them (`labels`); the other is the card drawn.
const ARTIFACT_CREATURES_DEAL_DAMAGE: u8 = 0;

/// "Each opponent faces a villainous choice \u{2014} Each artifact creature you control deals 1 damage to that opponent, or you draw a card
/// and chaos ensues." (CR 701.55): in turn order, each choice carried out before the next opponent faces theirs (CR 701.55d).
/// "Chaos ensues" triggers the chaos abilities of the face-up plane (CR 311.7); no game here has a planar deck, so there is no plane
/// and nothing more happens (CR 901.3).
fn each_opponent_faces_a_villainous_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let facing: Vec<PlayerId> = g.state().apnap().filter(|&player| player != you).collect();
    let card = item.ability.card;
    let options = [Label::Card(card, ARTIFACT_CREATURES_DEAL_DAMAGE), Label::Card(card, 1)];
    villainous::each_faces_a_choice(g, item, &facing, options, |g, player, chosen| {
        if chosen != ARTIFACT_CREATURES_DEAL_DAMAGE {
            return effects::draw(g, item, 1);
        }
        let mut creatures = g.permanents_of(you);
        creatures.retain(|&id| g.chars(id).is(CardType::Artifact) && g.chars(id).is(CardType::Creature));
        let hits: Vec<(ObjectId, Target, u32)> = creatures.into_iter().map(|id| (id, Target::Player(player), 1)).collect();
        g.damage_together(&hits);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_nonartifact_creature_dies),
            return_it_as_a_cyberman,
            "Whenever another nonartifact creature dies, return it to the battlefield under your control face down and tapped. It's a 2/2 Cyberman artifact creature.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            each_opponent_faces_a_villainous_choice,
            "At the beginning of your end step, each opponent faces a villainous choice \u{2014} Each artifact creature you control deals 1 damage to that opponent, or you draw a card and chaos ensues.",
        ),
    ],
    labels: &["Each artifact creature Missy's controller controls deals 1 damage to you", "Missy's controller draws a card and chaos ensues"],
    ..oracle::MISSY
};

pub static EXTRA: &[&CardDef] = &[&face_down::CYBERMAN];
