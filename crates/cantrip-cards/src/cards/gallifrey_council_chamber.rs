use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When Gallifrey Council Chamber enters, surveil 1." (CR 701.25)
fn surveil_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 1)
}

/// "Spend this mana only to cast a Time Lord or Alien spell or activate an ability of a Time Lord or Alien" (CR 106.6, 109.2): a spell
/// with either subtype, or an ability of a permanent with either - not of such a card in a hand or graveyard.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            surveil_one,
            "When Gallifrey Council Chamber enters, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)",
        ),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::Subtypes(
                SubtypeSpells::of_any(&[Subtype::TimeLord, Subtype::Alien]).or_abilities_of_permanents(),
            )),
            "{T}: Add one mana of any color. Spend this mana only to cast a Time Lord or Alien spell or activate an ability of a Time Lord or Alien.",
        ),
    ],
    ..oracle::GALLIFREY_COUNCIL_CHAMBER
};
