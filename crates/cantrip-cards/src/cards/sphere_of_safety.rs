use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creatures can't attack you or planeswalkers you control unless their controller pays {X} for each of those creatures,
/// where X is the number of enchantments you control." (CR 508.1d, 508.1h): each creature attacking the source's controller
/// or a planeswalker they control costs {X}; one attacking another player or a battle costs nothing. X is counted as the
/// cost is determined, when the attackers are declared - the enchantment permanents its controller controls then, their
/// types read through the layers, Sphere of Safety itself among them. The cost is {X} at that X (CR 107.3c), a cost that
/// contains {X}, not that much generic mana in its place.
fn attack_cost(q: &dyn Query, asker: &Asker, _: ObjectId, target: Target) -> Option<ManaCost> {
    if !statics::attacks_you_or_your_planeswalker(q, asker, target) {
        return None;
    }
    let x = q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).is(CardType::Enchantment)).count();
    Some(ManaCost::defined_x(x as u32))
}

pub static CARD: CardDef = CardDef {
    attack_costs: &[attack_cost],
    ..oracle::SPHERE_OF_SAFETY
};
