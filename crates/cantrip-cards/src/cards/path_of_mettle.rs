use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "First strike, double strike, vigilance, or haste": whether `id` has any of the four.
fn has_any_of_the_four(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    [Keyword::FirstStrike, Keyword::DoubleStrike, Keyword::Vigilance, Keyword::Haste].into_iter().any(|k| chars.keywords.has(k))
}

/// "It deals 1 damage to each creature that doesn't have first strike, double strike, vigilance, or haste." (CR 120.3): at once.
fn damage_each_creature_without_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, 1, |g, id| !has_any_of_the_four(g, id));
    Ok(())
}

/// "Whenever you attack with at least two creatures that have first strike, double strike, vigilance, and/or haste" (CR 508.1m, 603.2):
/// one declaration with two or more creatures that each have any of them, once however many there are.
fn you_attack_with_two_that_have_any(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. }
            if *player == me.controller && q.state().attackers.iter().filter(|a| has_any_of_the_four(q, a.id)).count() >= 2 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Choose a creature at random that attacked this turn. Destroy that creature." (CR 701.8a, 508.1a): any player's creature that was
/// declared as an attacker this turn, attacking still or not. It isn't targeted, and an indestructible one may be chosen (the rulings).
fn destroy_a_random_attacker(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let mut attacked = effects::creatures_on_the_battlefield(g);
    attacked.retain(|&id| g.attacked_this_turn(id));
    if !attacked.is_empty() {
        let chosen = attacked[g.choose_at_random(attacked.len())];
        g.destroy(chosen);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{1}{R}, {T}"), effects::damage_each_opponent_n::<2>, "{1}{R}, {T}: Metzali deals 2 damage to each opponent."),
        ability(cost("{2}{W}, {T}"), destroy_a_random_attacker, "{2}{W}, {T}: Choose a creature at random that attacked this turn. Destroy that creature."),
    ],
    ..oracle::METZALI_TOWER_OF_TRIUMPH
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            damage_each_creature_without_them,
            "When Path of Mettle enters, it deals 1 damage to each creature that doesn't have first strike, double strike, vigilance, or haste.",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, you_attack_with_two_that_have_any),
            effects::transform_self,
            "Whenever you attack with at least two creatures that have first strike, double strike, vigilance, and/or haste, transform Path of Mettle.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::PATH_OF_METTLE
};
