use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature and at least one other Warrior attack" (CR 508.1, 603.2): one declaration of attackers with this creature
/// and another Warrior among them, whatever each attacks. The type is a word of this card's text (CR 612.2).
fn this_and_at_least_one_other_warrior_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { .. } = event else { return None };
    let warrior = q.words(me.source).subtype(Subtype::Warrior);
    let another = q.state().attackers.iter().any(|a| a.id != me.source && q.chars(a.id).has_subtype(warrior));
    if another && q.is_attacking(me.source) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, this_and_at_least_one_other_warrior_attack),
        effects::plus_one_counter_on_this,
        "Whenever this creature and at least one other Warrior attack, put a +1/+1 counter on this creature.",
    )],
    ..oracle::PAIRED_TACTICIAN
};
