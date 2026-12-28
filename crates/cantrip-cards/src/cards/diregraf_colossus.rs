use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with a +1/+1 counter on it for each Zombie card in your graveyard" (CR 614.1c, 614.12): counted as
/// it enters, in the graveyard of the player it enters under, so a Colossus entering from there counts itself (the ruling).
/// A card of any type with the subtype; Zombie is a word of this card's text (CR 612.2).
fn enters_with_counters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let zombie = g.words(entering.object).subtype(Subtype::Zombie);
    let zombies = g.graveyard_of(entering.controller).iter().filter(|&&id| g.chars(id).has_subtype(zombie)).count();
    entering.counters[CounterKind::PlusOne as usize] += zombies as i32;
    Ok(())
}

/// "Create a tapped 2/2 black Zombie creature token." (CR 111.1, 614.1c)
fn create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_counters),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Zombie) }>),
        create_a_tapped_zombie,
        "Whenever you cast a Zombie spell, create a tapped 2/2 black Zombie creature token.",
    )],
    ..oracle::DIREGRAF_COLOSSUS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
