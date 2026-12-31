use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_first_strike, plus_pt};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Attach it to target creature you control. If that creature is an Assassin, it gains deathtouch until end of turn." (CR
/// 701.3a, 608.2b, 608.2h): the target must still be legal; the deathtouch is the creature's own, so it is given even if this
/// Equipment has left the battlefield and isn't attached. Assassin is a word of this card's text (CR 612.2).
fn attach_and_give_an_assassin_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.attach(item.object, creature);
    g.end_sentence();
    let assassin = g.words(item.object).subtype(Subtype::Assassin);
    if g.chars(creature).has_subtype(assassin) {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Deathtouch);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            attach_and_give_an_assassin_deathtouch,
            "When this Equipment enters, attach it to target creature you control. If that creature is an Assassin, it gains deathtouch until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_first_strike, "Equipped creature gets +1/+0 and has first strike."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has first strike.").continues(),
    ],
    ..oracle::HIDDEN_BLADE
};
