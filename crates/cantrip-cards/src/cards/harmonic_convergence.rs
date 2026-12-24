use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Put all enchantments on top of their owners' libraries." (CR 401.4): every enchantment on the battlefield as the spell
/// resolves goes at once, each owner ordering their own.
fn put_all_enchantments_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let enchantments: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Enchantment)).collect();
    library::put_on_owners_libraries(g, item.object, &enchantments, LibraryPlace::Top)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], put_all_enchantments_on_top),
    ..oracle::HARMONIC_CONVERGENCE
};
