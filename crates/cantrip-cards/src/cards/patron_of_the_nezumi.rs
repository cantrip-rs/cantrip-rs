use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering, triggers};
use cantrip_oracle as oracle;

/// "Whenever a permanent is put into an opponent's graveyard" (CR 603.2c, 603.10a), from the battlefield, where permanents are (CR
/// 110.1): any permanent, a token too (CR 111.7), whoever controlled it. It goes to its owner's graveyard (CR 400.3), and "that
/// player" is that owner.
fn permanent_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |_, _| true)?;
    let owner = q.obj(old).owner;
    if q.state().opponents(me.controller).any(|o| o == owner) { Fired::about(Target::Player(owner)) } else { None }
}

pub static CARD: CardDef = CardDef {
    optional_cost: Some(offering::optional(offering::of_subtype::<{ lands::sub(Subtype::Rat) }>)),
    labels: &["Cast without offering", "Rat offering: Sacrifice a Rat"],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, permanent_put_into_an_opponents_graveyard),
        effects::that_player_loses_life::<1>,
        "Whenever a permanent is put into an opponent's graveyard, that player loses 1 life.",
    )],
    ..oracle::PATRON_OF_THE_NEZUMI
};
