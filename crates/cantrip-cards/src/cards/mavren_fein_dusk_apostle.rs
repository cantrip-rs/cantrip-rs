use cantrip_api::*;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

/// "Whenever one or more nontoken Vampires you control attack" (CR 508.1m, 603.2c): the shared matcher for the declared Vampires
/// its controller attacks with, a token left out; `once_per_batch` makes one trigger of a declaration.
fn you_attack_with_a_nontoken_vampire(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Vampire) }>(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    (!q.obj(attacker).token).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_nontoken_vampire),
        tokens::create_a_vampire_lifelink,
        "Whenever one or more nontoken Vampires you control attack, create a 1/1 white Vampire creature token with lifelink.",
    )
    .once_per_batch()],
    ..oracle::MAVREN_FEIN_DUSK_APOSTLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK];
