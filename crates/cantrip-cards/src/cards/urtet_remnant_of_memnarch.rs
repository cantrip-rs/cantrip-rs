use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers, your_turn};
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Myr artifact creature token." (CR 111.1)
fn create_a_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::MYR, 1)?;
    Ok(())
}

/// "Untap each Myr you control" (CR 701.26b): every Myr permanent, a creature or not, Urtet among them, all at once. Myr is a
/// word of this card's text (CR 612.2).
fn untap_each_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let myr = g.words(item.object).subtype(Subtype::Myr);
    let myrs: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(myr)).collect();
    g.untap_together(&myrs);
    Ok(())
}

/// "Put three +1/+1 counters on each Myr you control." (CR 122.1, 608.2)
fn three_counters_on_each_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_each_of_subtype_you_control(g, item, Subtype::Myr, CounterKind::PlusOne, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Myr) }>),
            create_a_myr,
            "Whenever you cast a Myr spell, create a 1/1 colorless Myr artifact creature token.",
        ),
        triggered(triggers::BEGINNING_OF_YOUR_COMBAT, untap_each_myr, "At the beginning of combat on your turn, untap each Myr you control."),
        ability(
            cost("{W}{U}{B}{R}{G}, {T}"),
            three_counters_on_each_myr,
            "{W}{U}{B}{R}{G}, {T}: Put three +1/+1 counters on each Myr you control. Activate only during your turn.",
        )
        .condition(your_turn),
    ],
    ..oracle::URTET_REMNANT_OF_MEMNARCH
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];
