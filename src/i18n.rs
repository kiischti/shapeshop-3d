//! English / French / German texts. Keys are the English texts.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Fr,
    De,
}

impl Lang {
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::De => "de",
        }
    }
    pub fn from_code(c: &str) -> Lang {
        match c {
            "fr" => Lang::Fr,
            "de" => Lang::De,
            _ => Lang::En,
        }
    }
}

/// (English, French, German)
const TABLE: &[(&str, &str, &str)] = &[
    // shapes
    ("Box hole", "Trou cube", "Loch-Quader"),
    ("Cylinder hole", "Trou cylindre", "Loch-Zylinder"),
    ("Box", "Cube", "Quader"),
    ("Cylinder", "Cylindre", "Zylinder"),
    ("Sphere", "Sphère", "Kugel"),
    ("Cone", "Cône", "Kegel"),
    ("Pyramid", "Pyramide", "Pyramide"),
    ("Roof", "Toit", "Dach"),
    ("Wedge", "Coin", "Keil"),
    ("Half sphere", "Demi-sphère", "Halbkugel"),
    ("Torus", "Tore", "Torus"),
    ("Tube", "Tube", "Rohr"),
    ("Polygon", "Polygone", "Vieleck"),
    ("Star", "Étoile", "Stern"),
    ("Heart", "Cœur", "Herz"),
    ("Text", "Texte", "Text"),
    ("Group", "Groupe", "Gruppe"),
    ("Imported", "Importé", "Importiert"),
    // toolbar
    ("New", "Nouveau", "Neu"),
    ("Start a new empty design", "Commencer un nouveau projet vide", "Ein neues leeres Projekt beginnen"),
    ("Open…", "Ouvrir…", "Öffnen…"),
    ("Save", "Enregistrer", "Speichern"),
    ("Save as…", "Enregistrer sous…", "Speichern unter…"),
    ("Export STL", "Exporter STL", "STL exportieren"),
    ("Everything", "Tout", "Alles"),
    ("Selected shapes", "Formes sélectionnées", "Ausgewählte Formen"),
    ("Import STL", "Importer STL", "STL importieren"),
    ("Undo", "Annuler", "Rückgängig"),
    ("Redo", "Rétablir", "Wiederholen"),
    ("Copy", "Copier", "Kopieren"),
    ("Paste", "Coller", "Einfügen"),
    ("Duplicate", "Dupliquer", "Duplizieren"),
    ("Delete", "Supprimer", "Löschen"),
    ("Ungroup", "Dégrouper", "Gruppierung aufheben"),
    ("Align", "Aligner", "Ausrichten"),
    ("Min", "Min", "Min"),
    ("Center", "Centre", "Mitte"),
    ("Max", "Max", "Max"),
    ("Mirror", "Miroir", "Spiegeln"),
    ("Flip left/right (X)", "Retourner gauche/droite (X)", "Links/rechts spiegeln (X)"),
    ("Flip front/back (Y)", "Retourner avant/arrière (Y)", "Vorne/hinten spiegeln (Y)"),
    ("Flip upside down (Z)", "Retourner haut/bas (Z)", "Oben/unten spiegeln (Z)"),
    ("Drop to plane", "Poser sur le plan", "Auf die Ebene legen"),
    ("Show all", "Tout afficher", "Alle anzeigen"),
    ("Language", "Langue", "Sprache"),
    // palette
    ("Shapes", "Formes", "Formen"),
    (
        "Drag a shape onto the workplane, or click it and then click where it goes.",
        "Fais glisser une forme sur le plan de travail, ou clique dessus puis clique à l'endroit voulu.",
        "Ziehe eine Form auf die Arbeitsebene oder klicke sie an und dann dorthin, wo sie hin soll.",
    ),
    // inspector
    ("shapes selected", "formes sélectionnées", "Formen ausgewählt"),
    ("Solid", "Solide", "Körper"),
    ("Hole", "Trou", "Loch"),
    (
        "Holes cut away from solids when you group them.",
        "Les trous creusent les solides quand tu les groupes.",
        "Löcher schneiden in Körper, wenn du sie gruppierst.",
    ),
    ("Keep original colors", "Garder les couleurs d'origine", "Ursprüngliche Farben behalten"),
    ("Size", "Taille", "Größe"),
    ("width", "largeur", "Breite"),
    ("depth", "profondeur", "Tiefe"),
    ("height", "hauteur", "Höhe"),
    ("Position", "Position", "Position"),
    ("Z (lift)", "Z (hauteur)", "Z (Höhe)"),
    ("Rotation", "Rotation", "Drehung"),
    ("All sizes in millimetres.", "Toutes les mesures en millimètres.", "Alle Maße in Millimetern."),
    ("Sides", "Côtés", "Seiten"),
    ("Top size", "Taille du haut", "Größe oben"),
    ("Thickness", "Épaisseur", "Dicke"),
    ("Wall", "Paroi", "Wand"),
    ("Points", "Branches", "Zacken"),
    ("Inner size", "Taille intérieure", "Innere Größe"),
    ("Lock", "Verrouiller", "Sperren"),
    (
        "A locked shape cannot be moved or changed.",
        "Une forme verrouillée ne peut pas être déplacée ni modifiée.",
        "Eine gesperrte Form kann nicht bewegt oder verändert werden.",
    ),
    ("Hide", "Masquer", "Ausblenden"),
    ("Locked", "Verrouillé", "Gesperrt"),
    // view
    ("Home view", "Vue de départ", "Startansicht"),
    ("Go back to the starting view", "Revenir à la vue de départ", "Zurück zur Startansicht"),
    ("Fit all", "Tout voir", "Alles zeigen"),
    (
        "Show everything (F fits the selection)",
        "Tout afficher (F cadre la sélection)",
        "Alles anzeigen (F zeigt die Auswahl)",
    ),
    ("Zoom in", "Zoom +", "Vergrößern"),
    ("Zoom out", "Zoom −", "Verkleinern"),
    ("Flat view", "Vue plate", "Flache Ansicht"),
    ("Depth view", "Vue en relief", "Tiefenansicht"),
    (
        "Switch between perspective and flat (orthographic) view",
        "Basculer entre vue en perspective et vue plate (orthographique)",
        "Zwischen Perspektive und flacher (orthografischer) Ansicht wechseln",
    ),
    ("Workplane", "Plan de travail", "Arbeitsebene"),
    ("Snap grid", "Grille magnétique", "Raster"),
    ("Off", "Désactivée", "Aus"),
    // view cube
    ("RIGHT", "DROITE", "RECHTS"),
    ("LEFT", "GAUCHE", "LINKS"),
    ("BACK", "ARRIÈRE", "HINTEN"),
    ("FRONT", "AVANT", "VORNE"),
    ("TOP", "DESSUS", "OBEN"),
    ("BOTTOM", "DESSOUS", "UNTEN"),
    // status bar
    (
        "Click on the workplane to place the shape. Esc cancels.",
        "Clique sur le plan de travail pour poser la forme. Échap pour annuler.",
        "Klicke auf die Arbeitsebene, um die Form abzulegen. Esc bricht ab.",
    ),
    (
        "Rotating in 15° steps. Hold Shift for 1° steps.",
        "Rotation par pas de 15°. Maintiens Maj pour des pas de 1°.",
        "Drehen in 15°-Schritten. Umschalt gedrückt halten für 1°-Schritte.",
    ),
    (
        "Hold Shift to keep the proportions.",
        "Maintiens Maj pour garder les proportions.",
        "Umschalt gedrückt halten, um die Proportionen zu behalten.",
    ),
    (
        "Right-drag: turn the view · Shift+right-drag or middle-drag: slide · Scroll: zoom · Drag on empty space: select several",
        "Glisser clic droit : tourner la vue · Maj+clic droit ou molette enfoncée : déplacer · Molette : zoom · Glisser dans le vide : sélectionner plusieurs",
        "Rechts ziehen: Ansicht drehen · Umschalt+rechts oder Mitteltaste ziehen: verschieben · Mausrad: Zoom · Im Leeren ziehen: mehrere auswählen",
    ),
    (
        "Drag shapes to move them · White squares: resize · Black cone: lift · Curved arrows: rotate · Alt-drag: copy",
        "Glisse les formes pour les déplacer · Carrés blancs : taille · Cône noir : soulever · Flèches courbes : tourner · Alt+glisser : copier",
        "Formen ziehen zum Bewegen · Weiße Quadrate: Größe · Schwarzer Kegel: anheben · Bogenpfeile: drehen · Alt+ziehen: kopieren",
    ),
    ("Untitled design", "Projet sans titre", "Unbenanntes Projekt"),
    ("shapes", "formes", "Formen"),
    // slicer
    ("Send to PrusaSlicer", "Envoyer à PrusaSlicer", "An PrusaSlicer senden"),
    (
        "Opens your design in PrusaSlicer, ready to slice. Right-click to choose where PrusaSlicer is installed.",
        "Ouvre ton projet dans PrusaSlicer, prêt à trancher. Clic droit pour indiquer où PrusaSlicer est installé.",
        "Öffnet dein Projekt in PrusaSlicer, bereit zum Slicen. Rechtsklick, um anzugeben, wo PrusaSlicer installiert ist.",
    ),
    ("Where is PrusaSlicer installed?", "Où PrusaSlicer est-il installé ?", "Wo ist PrusaSlicer installiert?"),
    ("Sent to PrusaSlicer.", "Envoyé à PrusaSlicer.", "An PrusaSlicer gesendet."),
    (
        "PrusaSlicer was not found. Please show where it is installed.",
        "PrusaSlicer est introuvable. Indique où il est installé.",
        "PrusaSlicer wurde nicht gefunden. Bitte zeige, wo es installiert ist.",
    ),
    ("PrusaSlicer could not be started.", "Impossible de lancer PrusaSlicer.", "PrusaSlicer konnte nicht gestartet werden."),
    // dialogs and messages
    ("Start a new design?", "Commencer un nouveau projet ?", "Neues Projekt beginnen?"),
    (
        "Everything on the workplane will be removed. Save first if you want to keep it.",
        "Tout ce qui est sur le plan de travail sera effacé. Enregistre d'abord si tu veux le garder.",
        "Alles auf der Arbeitsebene wird entfernt. Speichere vorher, wenn du es behalten willst.",
    ),
    ("Start new", "Nouveau projet", "Neu beginnen"),
    ("Cancel", "Annuler", "Abbrechen"),
    ("Could not open this file.", "Impossible d'ouvrir ce fichier.", "Diese Datei konnte nicht geöffnet werden."),
    ("ShapeShop design", "Projet ShapeShop", "ShapeShop-Projekt"),
    ("Saved.", "Enregistré.", "Gespeichert."),
    ("Could not save the file.", "Impossible d'enregistrer le fichier.", "Die Datei konnte nicht gespeichert werden."),
    (
        "Nothing to export: add a solid shape first.",
        "Rien à exporter : ajoute d'abord une forme solide.",
        "Nichts zu exportieren: füge zuerst eine feste Form hinzu.",
    ),
    ("Exported for 3D printing.", "Exporté pour l'impression 3D.", "Für den 3D-Druck exportiert."),
    (
        "Select two or more shapes to group them.",
        "Sélectionne au moins deux formes pour les grouper.",
        "Wähle mindestens zwei Formen aus, um sie zu gruppieren.",
    ),
];

pub fn t(lang: Lang, s: &'static str) -> &'static str {
    if lang == Lang::En {
        return s;
    }
    for (en, fr, de) in TABLE {
        if *en == s {
            return if lang == Lang::Fr { fr } else { de };
        }
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_duplicate_keys() {
        let mut keys: Vec<&str> = super::TABLE.iter().map(|r| r.0).collect();
        keys.sort();
        let n = keys.len();
        keys.dedup();
        assert_eq!(n, keys.len());
    }
}
