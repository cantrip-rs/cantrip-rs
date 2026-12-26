use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Until your next turn, whenever a creature deals combat damage to Vraska" (CR 603.7b, 510.2): the delayed ability watches Vraska
/// (its subject); the creature that dealt the damage is the trigger's own.
fn a_creature_deals_combat_damage_to_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Object(hurt), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && *hurt == me.source && q.chars(*dealer).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*dealer))
        }
        _ => None,
    }
}

fn watch_this_until_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::until_your_next_turn_watching(g, item, 0, item.object);
    Ok(())
}

/// The 1/1 black Assassin creature token of −7 (CR 111.1, 111.4). No other card makes it yet.
pub static ASSASSIN_OF_PLAYERS: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::that_player_loses_the_game,
        "Whenever this token deals combat damage to a player, that player loses the game.",
    )],
    text: "Whenever this token deals combat damage to a player, that player loses the game.",
    ..token!(Assassin)
};

fn create_three_assassins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ASSASSIN_OF_PLAYERS, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            watch_this_until_your_next_turn,
            "+1: Until your next turn, whenever a creature deals combat damage to Vraska, destroy that creature.",
        ),
        ability(loyalty(-3), effects::destroy_first_target, "\u{2212}3: Destroy target nonland permanent.").targets(&[targets::NONLAND_PERMANENT]),
        ability(
            loyalty(-7),
            create_three_assassins,
            "\u{2212}7: Create three 1/1 black Assassin creature tokens with \"Whenever this token deals combat damage to a player, that player loses the game.\"",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, a_creature_deals_combat_damage_to_this),
        effects::destroy_subject,
        "Whenever a creature deals combat damage to Vraska, destroy that creature.",
    )],
    ..oracle::VRASKA_THE_UNSEEN
};

pub static EXTRA: &[&CardDef] = &[&ASSASSIN_OF_PLAYERS];
