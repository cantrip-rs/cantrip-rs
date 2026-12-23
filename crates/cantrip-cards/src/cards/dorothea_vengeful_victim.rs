use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{delayed, disturb, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The 4/4 white Spirit creature token with flying (CR 111.4).
pub static WHITE_FLYING_SPIRIT_4_4: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Spirit)
};

/// "Create a 4/4 white Spirit creature token with flying that's tapped and attacking. Sacrifice that token at end of combat."
/// (CR 508.4, 603.7): the token attacks what its controller chooses and was never declared as an attacker (the rulings). The
/// ability is the enchanted creature's, so "you" is that creature's controller, whoever controls the Aura. The delayed ability
/// is about the tokens made, whatever a replacement made of them.
fn create_an_attacking_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spirit = g.card_id(&WHITE_FLYING_SPIRIT_4_4);
    let made = create_attacking_of_your_choice(g, item.controller, item.object, spirit, 1, true)?;
    if !made.is_empty() {
        g.delayed_trigger_about(
            DelayedWhen::Step { step: Step::EndOfCombat, on_turn_of: None },
            item.object,
            item.controller,
            AbilityRef::delayed(item.ability.card, 1),
            &made,
        );
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature attacks, create a 4/4 white Spirit creature token with flying that's tapped and attacking. Sacrifice that token at end of combat.\"",
    )],
    delayed: &[
        triggered(
            triggers::THIS_ATTACKS,
            create_an_attacking_spirit,
            "Whenever this creature attacks, create a 4/4 white Spirit creature token with flying that's tapped and attacking. Sacrifice that token at end of combat.",
        ),
        delayed_trigger(delayed::sacrifice_created, "Sacrifice that token at end of combat."),
    ],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::DOROTHEAS_RETRIBUTION
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        delayed::at_end_of_combat_about_this,
        "When Dorothea attacks or blocks, sacrifice it at end of combat.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "When Dorothea attacks or blocks, sacrifice it at end of combat.")],
    ways: &[disturb::way(cost("{1}{W}{U}"), "Disturb {1}{W}{U}")],
    back: Some(&BACK),
    ..oracle::DOROTHEA_VENGEFUL_VICTIM
};

pub static EXTRA: &[&CardDef] = &[&WHITE_FLYING_SPIRIT_4_4];
