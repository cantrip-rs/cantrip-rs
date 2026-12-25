use cantrip_api::*;
use cantrip_mechanics::fight;
use cantrip_mechanics::statics::{grant_delayed_ability, have_haste};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{self, THIS_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

/// "As long as it was cast" (CR 400.7, 608.3): this permanent is the spell that was cast (a Cast event whose spell is it, or that
/// spell became it), so a Tarrasque put onto the battlefield without being cast has neither haste nor ward.
fn was_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source
        && view.history().all().iter().any(|r| matches!(&r.event, Event::Cast(c) if c.spell == source || view.state().obj(c.spell).became == Some(source)))
}

/// "Whenever The Tarrasque attacks, it fights target creature defending player controls." Fighting is not optional (CR 701.14a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_SUBJECT, fight::this_fights_first_target, "Whenever The Tarrasque attacks, it fights target creature defending player controls.")
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    // "has haste and ward {10} as long as it was cast": the ward is granted to it as a delayed ability (as Lavaspur Boots grants its own).
    delayed: &[triggers::ward::<10>("Ward {10} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {10}.)")],
    statics: &[
        static_ability(Layer::Ability, was_cast, have_haste, "As long as it was cast, The Tarrasque has haste."),
        static_ability(Layer::Ability, was_cast, grant_delayed_ability, "As long as it was cast, The Tarrasque has ward {10}."),
    ],
    ..oracle::THE_TARRASQUE
};
