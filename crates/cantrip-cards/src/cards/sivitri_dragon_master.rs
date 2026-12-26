use cantrip_api::*;
use cantrip_mechanics::{effects, lands, library};
use cantrip_oracle as oracle;

const TOLL: &str = "Until your next turn, creatures can't attack you or planeswalkers you control unless their controller pays 2 life for each of those creatures.";

/// The +1 (CR 508.1d, 508.1h, 611.2c): a rule of the game about every creature, read as attackers are declared, protecting the player
/// who activated it, whatever becomes of Sivitri, until that player's next turn begins (CR 611.2a). Two of them cost 4 life a creature.
fn attacking_costs_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.add_lasting_rule(item, 0, Target::Player(you), Duration::UntilNextTurnOf(you));
    Ok(())
}

/// "Creatures": every creature, whoever controls it, as the rule is read.
fn every_creature(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            attacking_costs_life,
            "+1: Until your next turn, creatures can't attack you or planeswalkers you control unless their controller pays 2 life for each of those creatures.",
        ),
        ability(
            loyalty(-3),
            library::search_for_a_dragon_card,
            "\u{2212}3: Search your library for a Dragon card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            loyalty(-7),
            effects::destroy_all_creatures_not_of_subtype::<{ lands::sub(Subtype::Dragon) }>,
            "\u{2212}7: Destroy all non-Dragon creatures.",
        ),
    ],
    lasting_rules: &[LastingRule { text: TOLL, rule: LastingRuleKind::AttackingYouOrPlaneswalkersCostsLife(2), applies: every_creature }],
    ..oracle::SIVITRI_DRAGON_MASTER
};
