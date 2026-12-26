use cantrip_api::*;
use cantrip_mechanics::{combat, effects, tokens};
use cantrip_oracle as oracle;

/// "Whenever a Warrior attacks" (CR 508.1m): any creature of that type (a word of this text, CR 612.2) declared as an attacker,
/// whoever controls it. The tokens this makes enter attacking and were never declared, so they trigger nothing (CR 508.4).
fn a_warrior_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.chars(*attacker).has_subtype(q.words(me.source).subtype(Subtype::Warrior)) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

const ASK: Question = Question::new(
    "CreateToken",
    "have its controller create a Warrior token?",
    "The Warrior's controller creates a 1/1 white Warrior creature token that's tapped and attacking",
    "Create",
    "Don't create",
);

/// "You may have its controller create a 1/1 white Warrior creature token that's tapped and attacking" (CR 608.2h, 508.4): Najeela's
/// controller decides, and the player who controls the Warrior, or last did, makes the token and chooses what it attacks.
fn its_controller_may_create_a_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(warrior) = item.subject else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let its_controller = g.controller(warrior);
        let warrior_token = g.card_id(&tokens::WARRIOR_WHITE);
        combat::create_attacking_of_your_choice(g, its_controller, item.object, warrior_token, 1, true)?;
    }
    Ok(())
}

/// "Untap all attacking creatures. They gain trample, lifelink, and haste until end of turn. After this phase, there is an additional
/// combat phase" (CR 500.8): the creatures attacking as the ability resolves, whoever controls them, one already untapped among
/// them.
fn untap_attackers_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacking = effects::untap_all_attacking_creatures(g);
    g.end_sentence();
    instruction(g, |g| {
        for attacker in attacking {
            for keyword in [Keyword::Trample, Keyword::Lifelink, Keyword::Haste] {
                effects::gain_until_end_of_turn(g, item.object, attacker, keyword);
            }
        }
    });
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, a_warrior_attacks),
            its_controller_may_create_a_warrior,
            "Whenever a Warrior attacks, you may have its controller create a 1/1 white Warrior creature token that's tapped and attacking.",
        ),
        ability(
            cost("{W}{U}{B}{R}{G}"),
            untap_attackers_and_add_a_combat_phase,
            "{W}{U}{B}{R}{G}: Untap all attacking creatures. They gain trample, lifelink, and haste until end of turn. After this phase, there is an additional combat phase. Activate only during combat.",
        )
        .condition(combat::activate_only_during_combat),
    ],
    ..oracle::NAJEELA_THE_BLADE_BLOSSOM
};

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_WHITE];
