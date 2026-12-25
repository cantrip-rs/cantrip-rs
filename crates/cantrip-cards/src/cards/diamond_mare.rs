use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell of the chosen color" (CR 603.2): the spell's colors on the stack, the color chosen for the ability
/// that asks (`Query::linked_to`).
fn you_cast_a_spell_of_the_chosen_color(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == asker.controller => {
            let chosen = q.state().chosen_color(q.linked_to(asker))?;
            q.chars(*spell).colors.has(chosen).then_some(Fired::default())
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_of_the_chosen_color),
        effects::gain_one_life,
        "Whenever you cast a spell of the chosen color, you gain 1 life.",
    )],
    ..oracle::DIAMOND_MARE
};
