//! Sets for the rules a resolving spell or ability makes (`LastingRule`, CR 611.2c).

use cantrip_api::*;

/// "Creatures without flying" (CR 611.2c), asked as the rule is read: a creature that loses flying or enters after the rule began
/// is one too (Seismic Elemental's ruling, 2015-06-22), and one that gains flying is one no more. Falter, Magmatic Chasm, Seismic
/// Stomp and Seismic Elemental print it.
pub fn creatures_without_flying(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && !q.chars(id).keywords.has(Keyword::Flying)
}

/// The card's first `lasting_rules` entry, about no one object or player, until the turn ends (CR 514.2, 611.2a): the whole
/// effect of "creatures without flying can't block this turn", "creatures can't be blocked this turn" and the like, where the
/// entry's own set says which creatures. Falter, Chaos, Veiling Oddity, Goblin Diplomats and Seismic Elemental print one.
pub fn lasting_rule_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}

/// The one object the rule's words named as it began (`about`, `Game::add_lasting_rule`): "that creature", "that token". A
/// permanent that leaves and returns is a new object the rule never names (CR 400.7). Whippoorwill's "damage that would be
/// dealt to that creature this turn can't be prevented or dealt instead to another permanent or player", Howlsquad Heavy's
/// "that token attacks this combat if able", and Nettling Imp's, Norritt's and Arcum's Whistle's "that creature attacks this
/// turn if able" (`combat::MUST_ATTACK_THIS_TURN`).
pub fn the_object_named(_: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    about == Target::Object(id)
}
