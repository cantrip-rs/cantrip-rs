use cantrip_api::*;
use cantrip_mechanics::{prevention, tokens};
use cantrip_oracle as oracle;

/// "Create X 1/2 green Spider creature tokens with reach, where X is the number of creatures attacking you. Prevent all combat
/// damage that would be dealt this turn by non-Spider creatures." (CR 508.1b, 608.2h, 615.1): "attacking you" is attacking
/// the player, not a planeswalker of theirs; the creatures are counted as the spell resolves. The prevention is judged as the
/// damage would be dealt.
fn spiders_and_prevent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().attackers.iter().filter(|a| a.target == Target::Player(item.controller)).count() as u32;
    tokens::create(g, item.controller, &tokens::SPIDER_1_2, count)?;
    prevention::all_combat_damage_this_turn(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], spiders_and_prevent),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all combat damage dealt by non-Spider creatures",
        damage: "combat damage",
        applies: prevention::combat_damage_by_a_non::<{ Subtype::Spider as u16 }>,
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn by non-Spider creatures.")
    }],
    ..oracle::ARACHNOGENESIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIDER_1_2];
