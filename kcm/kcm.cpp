// Small loader for the System Settings page. Everything is read and decided by the program "powertide".
#include <KPluginFactory>
#include <KQuickConfigModule>
#include <QProcess>
#include <QSet>
#include <functional>

class PowertideKcm : public KQuickConfigModule
{
    Q_OBJECT
    Q_PROPERTY(QString rules READ rules WRITE setRules NOTIFY rulesChanged)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)

public:
    PowertideKcm(QObject *parent, const KPluginMetaData &data)
        : KQuickConfigModule(parent, data)
    {
        setButtons(Apply | Default);
    }

    QString rules() const { return m_rules; }
    QString error() const { return m_error; }

    void setRules(const QString &text)
    {
        if (text == m_rules)
            return;
        m_rules = text;
        Q_EMIT rulesChanged();
        setNeedsSave(m_rules != m_saved);
    }

    void load() override
    {
        m_saved = run({QStringLiteral("rules")});
        m_rules = m_saved;
        Q_EMIT rulesChanged();
        setNeedsSave(false);
    }

    void save() override
    {
        // An unreadable rule file leaves m_rules empty. It is never written over until starter rules are loaded.
        if (m_rules.isEmpty())
            return;
        run({QStringLiteral("save")}, m_rules.toUtf8());
        if (m_error.isEmpty())
            m_saved = m_rules;
        ask(QStringLiteral("status"));
        setNeedsSave(m_rules != m_saved);
    }

    void defaults() override
    {
        // Only fills the page with the starter rules; nothing is saved until Apply.
        const QString starter = run({QStringLiteral("defaults")});
        if (!starter.isEmpty())
            setRules(starter);
    }

    // Asks for a reading and answers later through answered(), so the window never waits.
    Q_INVOKABLE void ask(const QString &what)
    {
        static const QSet<QString> known{QStringLiteral("status"), QStringLiteral("check"), QStringLiteral("report"),
                                         QStringLiteral("checkup"), QStringLiteral("apps"), QStringLiteral("power"),
                                         QStringLiteral("clear-history"), QStringLiteral("version")};
        if (!known.contains(what) || m_asking.contains(what))
            return;
        m_asking.insert(what);
        auto *p = new QProcess(this);
        connect(p, &QProcess::finished, this, [this, p, what](int code, QProcess::ExitStatus status) {
            m_asking.remove(what);
            if (status == QProcess::NormalExit && code == 0)
                Q_EMIT answered(what, QString::fromUtf8(p->readAllStandardOutput()));
            p->deleteLater();
        });
        connect(p, &QProcess::errorOccurred, this, [this, p, what](QProcess::ProcessError e) {
            if (e == QProcess::FailedToStart) {
                m_asking.remove(what);
                p->deleteLater();
            }
        });
        QStringList args{what};
        if (what == QLatin1String("check"))
            args << QStringLiteral("--json");
        p->start(QStringLiteral(POWERTIDE_BIN), args);
    }

    // Turns full control on or off at once. The answer comes with the next status.
    Q_INVOKABLE void control(bool on)
    {
        finish(QStringLiteral(POWERTIDE_BIN), {QStringLiteral("control"), on ? QStringLiteral("on") : QStringLiteral("off")}, QStringLiteral("control"));
    }

    // Asks for a password in the system's own window, then turns the auto-cpufreq service off or on.
    Q_INVOKABLE void autoCpufreq(bool on)
    {
        finish(QStringLiteral("/usr/bin/pkexec"), {QStringLiteral("/usr/lib/powertide/auto-cpufreq"), on ? QStringLiteral("on") : QStringLiteral("off")},
               QStringLiteral("auto-cpufreq"));
    }

    // Asks the update source for a newer version. Needs no password.
    Q_INVOKABLE void checkUpdate()
    {
        finish(QStringLiteral(POWERTIDE_BIN), {QStringLiteral("update-check")}, QStringLiteral("update-check"));
    }

    // These two ask for a password in the system's own window.
    Q_INVOKABLE void installUpdate()
    {
        finish(QStringLiteral("/usr/bin/pkexec"), {QStringLiteral("/usr/lib/powertide/update"), QStringLiteral("install")}, QStringLiteral("update"));
    }
    Q_INVOKABLE void autoUpdate(bool on)
    {
        finish(QStringLiteral("/usr/bin/pkexec"), {QStringLiteral("/usr/lib/powertide/update"), on ? QStringLiteral("auto-on") : QStringLiteral("auto-off")},
               QStringLiteral("update-auto"));
    }

Q_SIGNALS:
    void rulesChanged();
    void errorChanged();
    void answered(const QString &what, const QString &text);

    void started(const QString &what);

    // The result of a step that changes or checks something: an empty problem means it worked.
    void finished(const QString &what, const QString &problem);

private:
    void finish(const QString &program, const QStringList &args, const QString &what)
    {
        if (m_asking.contains(what))
            return;
        m_asking.insert(what);
        Q_EMIT started(what);
        auto *p = new QProcess(this);
        auto done = [this, p, what](const QString &problem) {
            m_asking.remove(what);
            Q_EMIT finished(what, problem);
            p->deleteLater();
        };
        connect(p, &QProcess::finished, this, [p, done](int code, QProcess::ExitStatus status) {
            const QString err = QString::fromUtf8(p->readAllStandardError()).trimmed();
            // pkexec ends with 126 when the password window is closed. That is a choice, not a problem.
            const bool fine = status == QProcess::NormalExit && (code == 0 || code == 126);
            done(fine ? QString() : (err.isEmpty() ? QStringLiteral("That did not work.") : err));
        });
        connect(p, &QProcess::errorOccurred, this, [done](QProcess::ProcessError e) {
            if (e == QProcess::FailedToStart)
                done(QStringLiteral("The program could not be started."));
        });
        p->start(program, args);
    }

    QString run(const QStringList &args, const QByteArray &input = {})
    {
        // Only the installed program is started, never one found through PATH.
        QProcess p;
        p.start(QStringLiteral(POWERTIDE_BIN), args);
        if (!input.isEmpty())
            p.write(input);
        p.closeWriteChannel();
        const bool ok = p.waitForFinished(5000) && p.exitStatus() == QProcess::NormalExit && p.exitCode() == 0;
        const QString err = ok ? QString() : QString::fromUtf8(p.readAllStandardError()).trimmed();
        m_error = ok ? QString() : (err.isEmpty() ? QStringLiteral("Powertide did not answer") : err);
        Q_EMIT errorChanged();
        return ok ? QString::fromUtf8(p.readAllStandardOutput()) : QString();
    }

    QString m_rules, m_saved, m_error;
    QSet<QString> m_asking;
};

K_PLUGIN_CLASS_WITH_JSON(PowertideKcm, "kcm_powertide.json")
#include "kcm.moc"
