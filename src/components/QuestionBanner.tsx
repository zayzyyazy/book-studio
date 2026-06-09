interface Props {
  question: string;
}

export function QuestionBanner({ question }: Props) {
  if (!question) return null;
  return (
    <div className="question-banner">
      <p>{question}</p>
    </div>
  );
}
