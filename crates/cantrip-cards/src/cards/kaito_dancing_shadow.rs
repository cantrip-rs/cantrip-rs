use cantrip_api::*;
use cantrip_mechanics::{choose, effects, lasting_rules, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more creatures you control deal combat damage to a player" (CR 510.2, 603.2c): each creature that dealt some is a
/// member of the batch for the player it damaged (`data[1]`, `batch_by_data`), so it triggers once for each player and is about them.
fn creatures_deal_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { target: Target::Player(player), .. } = event else { return None };
    let about_it = triggers::creature_you_control_deals_combat_damage_to_player_about_it(q, me, event)?;
    Some(Fired { data: [0, player.0 as u32], ..about_it })
}

/// "You may return one of them to its owner's hand. If you do, you may activate loyalty abilities of Kaito twice this turn rather
/// than only once" (CR 606.3, 608.2c): one of the creatures that dealt the damage, if it is still on the battlefield. "If you do" asks
/// whether that player chose to and did it, not where the creature ended up (CR 118.12, 614.6). The rule is about the Kaito whose ability
/// this is and is the ability's controller's; two of these at once still allow two activations, not three.
fn return_one_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut dealers: Vec<ObjectId> = Vec::new();
    for &creature in g.event_objects(item) {
        if g.is_on_battlefield(creature) && !dealers.contains(&creature) {
            dealers.push(creature);
        }
    }
    let chosen = choose::select(g, you, item.object, Purpose::ReturnToHand, dealers, select::cards(select::up_to(1)))?;
    if chosen.is_empty() {
        return Ok(());
    }
    g.return_to_hand(&chosen);
    g.add_lasting_rule(item, 0, Target::Object(item.object), Duration::EndOfTurn);
    Ok(())
}

/// The Drone token of the last ability (CR 111.3), with its own triggered ability.
static DRONE: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    abilities: &[triggered(
        triggers::THIS_LEAVES,
        effects::each_opponent_loses_life_you_gain_life::<2>,
        "When this token leaves the battlefield, each opponent loses 2 life and you gain 2 life.",
    )],
    text: "Deathtouch\nWhen this token leaves the battlefield, each opponent loses 2 life and you gain 2 life.",
    ..token!(Drone)
};

fn create_a_drone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DRONE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, creatures_deal_combat_damage_to_a_player),
            return_one_of_them,
            "Whenever one or more creatures you control deal combat damage to a player, you may return one of them to its owner's hand. If you do, you may activate loyalty abilities of Kaito twice this turn rather than only once.",
        )
        .once_per_batch()
        .batch_by_data(),
        ability(
            loyalty(1),
            effects::first_target_cant_attack_or_block_until_your_next_turn,
            "+1: Up to one target creature can't attack or block until your next turn.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(0), effects::draw_a_card, "0: Draw a card."),
        ability(
            loyalty(-2),
            create_a_drone,
            "\u{2212}2: Create a 2/2 colorless Drone artifact creature token with deathtouch and \"When this token leaves the battlefield, each opponent loses 2 life and you gain 2 life.\"",
        ),
    ],
    lasting_rules: &[LastingRule {
        text: "you may activate loyalty abilities of Kaito twice this turn rather than only once.",
        rule: LastingRuleKind::LoyaltyAbilitiesTwice,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::KAITO_DANCING_SHADOW
};

pub static EXTRA: &[&CardDef] = &[&DRONE];
