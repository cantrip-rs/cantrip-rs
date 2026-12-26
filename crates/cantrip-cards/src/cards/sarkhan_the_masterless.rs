use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each Dragon you control deals 1 damage to that creature." (CR 120.2): every Dragon permanent controlled as it resolves, each the
/// source of its own damage, dealt at once to the attacker if it is still on the battlefield.
fn dragons_bite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    if !g.is_on_battlefield(attacker) {
        return Ok(());
    }
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).has_subtype(dragon))
        .map(|id| (id, Target::Object(attacker), 1))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

/// "Until end of turn, each planeswalker you control becomes a 4/4 red Dragon creature and gains flying." (CR 611.2c, 205.1a): the
/// planeswalkers controlled as it resolves, Sarkhan among them; they are no planeswalkers until the turn ends.
fn planeswalkers_become_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let planeswalkers: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Planeswalker)).collect();
    effects::become_only_red_dragon_creatures_4_4_until_end_of_turn(g, item, &planeswalkers, Keywords::of(&[Keyword::Flying]));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
            dragons_bite,
            "Whenever a creature attacks you or a planeswalker you control, each Dragon you control deals 1 damage to that creature.",
        ),
        ability(
            loyalty(1),
            planeswalkers_become_dragons,
            "+1: Until end of turn, each planeswalker you control becomes a 4/4 red Dragon creature and gains flying.",
        ),
        ability(loyalty(-3), tokens::create_a_dragon_4_4, "\u{2212}3: Create a 4/4 red Dragon creature token with flying."),
    ],
    ..oracle::SARKHAN_THE_MASTERLESS
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_4_4];
