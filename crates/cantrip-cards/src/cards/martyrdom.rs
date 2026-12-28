use cantrip_api::*;
use cantrip_mechanics::{effects, redirection, targets};
use cantrip_oracle as oracle;

/// "Only you may activate this ability." (CR 602.2, 109.5): "you" is the player who cast Martyrdom, the spell that gave the creature
/// the ability, whoever controls the creature now. It is said of the ability Martyrdom's effect gives, not of the one a static ability of
/// another permanent lends that permanent from the creature (Drana and Linvala, CR 113.2c).
fn caster_may_activate(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    matches!(asker.asks, Asking::Ability(AbilityInstance { acquisition, .. }) if acquisition.static_grant || q.obj(acquisition.granter).controller == player)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effects::first_target_gains_first_delayed_ability_until_end_of_turn),
    // The granted ability (the card's delayed ability 0).
    delayed: &[ability(Cost::mana(ManaCost::ZERO), redirection::next_one_damage_to_first_target_is_dealt_to_this,
        "{0}: The next 1 damage that would be dealt to target creature, planeswalker, or player this turn is dealt to this creature instead.")
        .targets(&[targets::CREATURE_PLANESWALKER_OR_PLAYER])
        .activated_by(caster_may_activate)],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 1 damage that would be dealt to target creature, planeswalker, or player this turn is dealt to this creature instead.")],
    ..oracle::MARTYRDOM
};
