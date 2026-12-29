use cantrip_api::*;
use cantrip_mechanics::{prevention, spent};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt this turn if {W} was spent to cast this spell. Each player loses 1 life for each
/// attacking creature they control if {B} was spent to cast this spell. (Do both if {W}{B} was spent.)" (CR 601.2h, 608.2c):
/// each sentence asks what was spent on the whole cost as it resolves; a copy had nothing spent. The losses are at once.
fn brume(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = Asker::spell(item.object, item.controller);
    if spent::one::<{ Mana::W as u8 }>(g, &asker) {
        prevention::all_combat_damage_this_turn(g, item, 0);
    }
    g.end_sentence();
    if spent::one::<{ Mana::B as u8 }>(g, &asker) {
        let losses: Vec<(PlayerId, i32)> = g
            .state()
            .apnap()
            .map(|p| (p, g.permanents_of(p).into_iter().filter(|&id| g.is_attacking(id) && g.chars(id).is(CardType::Creature)).count() as i32))
            .collect();
        g.lose_life_together(&losses);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], brume),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::BATWING_BRUME
};
