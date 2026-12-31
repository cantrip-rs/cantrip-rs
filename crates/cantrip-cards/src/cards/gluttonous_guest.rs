use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a Blood token" (CR 701.21a, 603.10a): a Blood token of this player's that a sacrifice moved from the
/// battlefield, read as it was when it left. One trigger for each Blood token, also when several are sacrificed together (CR 603.2c).
fn you_sacrifice_a_blood_token(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = triggers::sacrificed_by(q, me.controller, event)?;
    if q.obj(sacrificed).token && q.chars(sacrificed).has_subtype(Subtype::Blood) { Fired::PLAIN } else { None }
}

/// "When this creature enters, create a Blood token." (CR 603.6a, 111.10g)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| tokens::create_blood(g, item.controller), "When this creature enters, create a Blood token."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_blood_token),
            effects::gain_life_amount::<1>,
            "Whenever you sacrifice a Blood token, you gain 1 life.",
        ),
    ],
    ..oracle::GLUTTONOUS_GUEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
