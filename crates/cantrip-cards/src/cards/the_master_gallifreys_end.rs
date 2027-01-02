use cantrip_api::*;
use cantrip_mechanics::triggers::{self, Which};
use cantrip_mechanics::{choose, effects, villainous};
use cantrip_oracle as oracle;

/// The two options of the villainous choice, as the player facing it reads them (`labels`).
const LOSE_LIFE: u8 = 0;
const ITS_CONTROLLER_COPIES: u8 = 1;

/// "Whenever a nontoken artifact creature you control dies" (CR 700.4, 603.10a, 111.1), as it last existed on the battlefield: The Master
/// himself counts if he was an artifact then. The trigger is about that creature.
fn nontoken_artifact_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, Which::A, event, |q, old| {
        let chars = q.chars(old);
        !q.obj(old).token && chars.is(CardType::Artifact) && chars.is(CardType::Creature) && q.controller(old) == me.controller
    })?;
    Fired::about(Target::Object(old))
}

/// "You may exile it. If you do, choose an opponent with the most life among your opponents. That player faces a villainous choice"
/// (CR 608.2c, 608.2d, 701.55): the opponent is chosen once the card is in exile, among those tied for the most life then. The token
/// copies the card exiled, not the creature as it was on the battlefield (CR 707.2); each card, if the creature was merged (CR 731.3c).
fn may_exile_it_for_a_villainous_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = effects::may_exile_that_creature(g, item)?;
    if exiled.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let most = opponents.iter().map(|&p| g.state().player(p).life).max();
    let tied: Vec<PlayerId> = opponents.into_iter().filter(|&p| Some(g.state().player(p).life) == most).collect();
    let Some(facing) = choose::player(g, you, item.object, tied, "faces a villainous choice", 0)? else { return Ok(()) };
    let card = item.ability.card;
    let options = [Label::Card(card, LOSE_LIFE), Label::Card(card, ITS_CONTROLLER_COPIES)];
    villainous::each_faces_a_choice(g, item, &[facing], options, |g, player, chosen| {
        if chosen == LOSE_LIFE {
            g.lose_life(player, 4);
        } else {
            let copies: Vec<(Copiable, PlayerId)> = exiled.iter().map(|&card| (g.copiable_values(card), you)).collect();
            g.create_token_copies_together(&copies)?;
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nontoken_artifact_creature_you_control_dies),
        may_exile_it_for_a_villainous_choice,
        "Make Them Pay \u{2014} Whenever a nontoken artifact creature you control dies, you may exile it. If you do, choose an opponent with the most life among your opponents. That player faces a villainous choice \u{2014} They lose 4 life, or you create a token that's a copy of that card.",
    )],
    labels: &["You lose 4 life", "The Master's controller creates a token that's a copy of the exiled card"],
    ..oracle::THE_MASTER_GALLIFREYS_END
};
