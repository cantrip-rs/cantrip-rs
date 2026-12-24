use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Whenever you become the target of a spell" (CR 115.1, 603.2c): the controller is the player a spell names as its target, of
/// any player's spell, not of an ability (rulings 2010-06-15: an ability's target doesn't count, and the spell may be your own).
fn you_become_the_target_of_a_spell(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Player(player), ability: false, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "This creature enters tapped" (CR 614.1d): the shared tapped entry, as on Alley Assailant.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    // Flying; "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::Flying, Keyword::DoesNotUntap]),
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, you_become_the_target_of_a_spell),
        effects::may_untap_this_if_tapped,
        "Whenever you become the target of a spell, you may untap this creature.",
    )],
    ..oracle::DORMANT_GOMAZOA
};
